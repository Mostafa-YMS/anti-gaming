//! Keeps the shared file and this system's own copy of it up to date.

use std::{
    fs,
    path::{Path, PathBuf},
};

use anti_gaming_rules::{DailyLimit, Notice, TimeRules};
use jiff::{Timestamp, tz::TimeZone};
use serde::{Deserialize, Serialize};

use crate::{
    Error, System, Totals, file,
    key::{self, Key},
    shared::{self, Save, State},
};

const LAST_COPY: &str = "last-copy.json";

/// A new file after a missing or edited one starts this much higher. The other
/// system may have made saves that this one never saw, and the new file has to
/// be newer than those too.
const NEW_FILE_JUMP: u64 = 1_000_000_000;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Folders {
    /// Only for this system.
    pub own: PathBuf,
    /// Used by both systems. With one system, it is on that system's drive.
    pub shared: PathBuf,
}

/// Whether the shared file can be used now. The service has to find out,
/// because Ubuntu must not write while Windows is only half shut down.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Drive {
    Ready,
    Away,
}

/// This system's own copy, for when the shared file is away or lost.
#[derive(Serialize, Deserialize)]
struct LastCopy {
    /// The newest save this system knows from the shared file.
    base: Save,
    /// Where things are now, if that could not be shared yet.
    ahead: Option<State>,
    /// Whether data from before the systems were connected is in `base`.
    joined: bool,
}

/// The time rules, together with where they are saved.
pub struct Store {
    /// Change these freely, then call [`Store::save`].
    pub rules: TimeRules,
    totals: Totals,
    system: System,
    folders: Folders,
    base: Save,
    joined: bool,
    /// Whether the shared file was good, or replaced, since the service started.
    opened: bool,
    problem: Option<Error>,
}

impl Store {
    /// Sets up the first system. It makes the key and the shared file.
    pub fn set_up(
        folders: Folders,
        system: System,
        now: Timestamp,
        zone: TimeZone,
    ) -> Result<Self, Error> {
        // Otherwise running setup again would give a new hour.
        if folders.own.join(LAST_COPY).exists()
            || Key::load(&folders.own)?.is_some()
            || shared::exists(&folders.shared)
        {
            return Err(Error::AlreadySetUp);
        }
        file::at(&folders.own, fs::create_dir_all(&folders.own))?;
        Key::create(&folders.own)?;

        let own = folders.own.clone();
        let mut store = Self::load(folders, system, now, zone)?;
        store.opened = true;
        let result = store
            .save(Drive::Ready, false)
            .and_then(|_| store.or_problem());
        if result.is_err() {
            // So that setup can be tried again.
            file::remove(&own.join(LAST_COPY))?;
            key::forget(&own)?;
        }
        result
    }

    /// Opens the saved data when the service starts.
    ///
    /// This also works without the shared file or the key. [`Store::problem`]
    /// then says why, and clear games stay blocked.
    pub fn open(
        folders: Folders,
        system: System,
        drive: Drive,
        now: Timestamp,
        zone: TimeZone,
        game_is_open: bool,
    ) -> Result<(Self, Option<Notice>), Error> {
        let mut store = Self::load(folders, system, now, zone)?;
        let notice = store.save(drive, game_is_open)?;
        Ok((store, notice))
    }

    /// Connects this system to one that already has a shared file. Call
    /// [`take_key`](crate::take_key) first. If this system was used on its own
    /// before, both sets of data are combined.
    pub fn join(
        folders: Folders,
        system: System,
        now: Timestamp,
        zone: TimeZone,
        game_is_open: bool,
    ) -> Result<(Self, Option<Notice>), Error> {
        let mut store = Self::load(folders, system, now, zone)?;
        let key = Key::load(&store.folders.own)?.ok_or(Error::KeyMissing)?;
        let shared = shared::read(&store.folders.shared, &key)?
            .newest
            .ok_or(Error::NothingToJoin)?;

        let has_own_data = store.base.number > 0;
        let mut notice = None;
        // Doing this twice would count the same play twice.
        if has_own_data && !store.joined {
            let alone = store.state();
            let before = store.last_copy(Some(alone.clone()));

            store.rules = shared.state.rules.clone();
            store.totals = shared.state.totals.clone();
            store.base = shared;
            store.joined = true;
            store.opened = true;
            notice = store.rules.join(&alone.rules, game_is_open);
            store.totals.add_own(&alone.totals, system);

            store.save(Drive::Ready, false)?;
            if store.problem.is_some() {
                store.write_last_copy(&before)?;
            }
        } else {
            store.joined = true;
            store.save(Drive::Ready, false)?;
        }
        Ok((store.or_problem()?, notice))
    }

    /// Saves everything, after taking over anything newer in the shared file.
    ///
    /// It only fails if this system's own folder cannot be used. A problem with
    /// the shared file is kept in [`Store::problem`], and the next save tries
    /// again.
    pub fn save(&mut self, drive: Drive, game_is_open: bool) -> Result<Option<Notice>, Error> {
        self.totals.follow(&self.rules, self.system);
        let mut notice = None;
        self.problem = self.share(drive, game_is_open, &mut notice).err();
        if self.problem.is_some() {
            let state = self.state();
            let ahead = (state != self.base.state).then_some(state);
            self.write_last_copy(&self.last_copy(ahead))?;
        }
        Ok(notice)
    }

    /// Why the shared file could not be used the last time.
    pub fn problem(&self) -> Option<&Error> {
        self.problem.as_ref()
    }

    /// Whether clear games have to be closed. This is also true until the
    /// shared file could be opened once.
    pub fn games_are_blocked(&self) -> bool {
        !self.opened || self.rules.games_are_blocked()
    }

    /// Whether another game may open.
    pub fn can_start_game(&self) -> bool {
        self.opened && self.rules.can_start_game()
    }

    /// Whether the limit, the free days and the time zone may change. Without
    /// the shared file, the other system could miss the change.
    pub fn can_change_settings(&self) -> bool {
        self.opened && self.problem.is_none()
    }

    /// Daily play on each system, as of the last save.
    pub fn totals(&self) -> &Totals {
        &self.totals
    }

    fn load(
        folders: Folders,
        system: System,
        now: Timestamp,
        zone: TimeZone,
    ) -> Result<Self, Error> {
        let copy = match file::read(&folders.own.join(LAST_COPY))? {
            Some(json) => shared::from_json::<LastCopy>(&json)?,
            None => None,
        };
        let copy = copy.unwrap_or_else(|| LastCopy {
            base: Save {
                number: 0,
                state: State {
                    rules: TimeRules::new(now, zone, DailyLimit::MAX),
                    totals: Totals::default(),
                },
            },
            ahead: None,
            joined: false,
        });
        let State { rules, totals } = copy.ahead.unwrap_or_else(|| copy.base.state.clone());
        Ok(Self {
            rules,
            totals,
            system,
            folders,
            base: copy.base,
            joined: copy.joined,
            opened: false,
            problem: None,
        })
    }

    fn share(
        &mut self,
        drive: Drive,
        game_is_open: bool,
        notice: &mut Option<Notice>,
    ) -> Result<(), Error> {
        if drive == Drive::Away {
            return Err(Error::DriveAway);
        }
        let key = Key::load(&self.folders.own)?.ok_or(Error::KeyMissing)?;
        let found = shared::read(&self.folders.shared, &key)?;

        let mut number = self.base.number + 1;
        match &found.newest {
            // The other system was used since. Two different saves can have the
            // same number if a power cut undid the last one here.
            Some(save)
                if save.number > self.base.number
                    || (save.number == self.base.number && !save.is_same_as(&self.base)?) =>
            {
                number = save.number + 1;
                *notice = self.take_over(save.clone());
            }
            // The normal case. A power cut can undo one save, but not more.
            Some(save) if save.number + 1 >= self.base.number => {}
            // The file is gone, edited or replaced by an older one. While the
            // service runs, nobody else can have played, so its own copy is
            // right. When it starts, there is no way to know.
            _ if self.opened => {}
            _ => {
                shared::make_folder(&self.folders.shared)?;
                number = self.base.number + NEW_FILE_JUMP;
                *notice = self.rules.block_today(game_is_open);
            }
        }

        let save = Save {
            number,
            state: self.state(),
        };
        // The own copy goes first. If the power is cut in between, it is one
        // save ahead, which the next start knows how to handle.
        self.write_last_copy(&LastCopy {
            base: save.clone(),
            ahead: None,
            joined: self.joined,
        })?;
        shared::write(&self.folders.shared, &key, &save, &found)?;
        self.base = save;
        self.opened = true;
        Ok(())
    }

    /// Goes on from a newer save, and adds what was played here since.
    fn take_over(&mut self, save: Save) -> Option<Notice> {
        let here = self.state();
        self.rules = save.state.rules.clone();
        self.totals = save.state.totals.clone();
        let notice = self
            .rules
            .add_play_since(&self.base.state.rules, &here.rules);
        self.totals.add_own(&here.totals, self.system);
        self.totals.follow(&self.rules, self.system);
        self.base = save;
        notice
    }

    fn state(&self) -> State {
        State {
            rules: self.rules.clone(),
            totals: self.totals.clone(),
        }
    }

    fn last_copy(&self, ahead: Option<State>) -> LastCopy {
        LastCopy {
            base: self.base.clone(),
            ahead,
            joined: self.joined,
        }
    }

    fn write_last_copy(&self, copy: &LastCopy) -> Result<(), Error> {
        let path: &Path = &self.folders.own.join(LAST_COPY);
        file::write(path, shared::to_json(copy)?.as_bytes())
    }

    fn or_problem(mut self) -> Result<Self, Error> {
        match self.problem.take() {
            Some(problem) => Err(problem),
            None => Ok(self),
        }
    }
}
