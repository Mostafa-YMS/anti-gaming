//! What was played on one day, and what that day leaves owed.

use std::{
    collections::{BTreeMap, BTreeSet},
    time::Duration,
};

use jiff::civil::Date;

use crate::DailyLimit;

/// A name that stays the same for one app. Detection decides what it holds.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct AppId(pub String);

/// Play that comes off later days.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct Owed {
    /// Extra play from a wrong date. Carries over until it is paid back.
    pub(crate) moved_date: Duration,
    /// Time in unsure apps after the hour was over. Costs at most one hour.
    pub(crate) unsure: Duration,
}

impl Owed {
    /// Takes what is owed off one normal day. Gives the time that is left for
    /// play, and what is still owed afterwards.
    pub(crate) fn pay_from(self, limit: Duration) -> (Duration, Owed) {
        // Unsure time goes first: it can only be paid from this one day.
        let after_unsure = limit.saturating_sub(self.unsure);
        let left_to_play = after_unsure.saturating_sub(self.moved_date);
        let still_owed = Owed {
            moved_date: self.moved_date.saturating_sub(after_unsure),
            unsure: Duration::ZERO,
        };
        (left_to_play, still_owed)
    }

    pub(crate) fn is_zero(self) -> bool {
        self == Owed::default()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Day {
    pub(crate) date: Date,
    pub(crate) limit: DailyLimit,
    games: Duration,
    /// Time in unsure apps. Two apps can be used at once, so each stretch is
    /// kept under all the apps in it. It is given back once all are cleared.
    unsure: BTreeMap<BTreeSet<AppId>, Duration>,
    /// Lowering the limit never turns earlier play into owed time. This is the
    /// play that was fine under the older limit, plus the save warning.
    kept: Duration,
    /// Games from later dates that turned out to belong to this day, and did
    /// not fit in it.
    moved_date_games: Duration,
}

impl Day {
    pub(crate) fn new(date: Date, limit: DailyLimit) -> Self {
        Self {
            date,
            limit,
            games: Duration::ZERO,
            unsure: BTreeMap::new(),
            kept: Duration::ZERO,
            moved_date_games: Duration::ZERO,
        }
    }

    pub(crate) fn add_games(&mut self, time: Duration) {
        self.games += time;
    }

    pub(crate) fn add_unsure(&mut self, apps: BTreeSet<AppId>, time: Duration) {
        if !time.is_zero() {
            *self.unsure.entry(apps).or_default() += time;
        }
    }

    pub(crate) fn played(&self) -> Duration {
        self.games + self.unsure.values().sum::<Duration>()
    }

    /// The most play this day can have, if it is a normal day.
    fn allowance(&self, owed: Owed) -> Duration {
        owed.pay_from(self.limit.duration()).0.max(self.kept)
    }

    pub(crate) fn left(&self, owed: Owed) -> Duration {
        self.allowance(owed).saturating_sub(self.played())
    }

    /// What is owed once this normal day is over.
    pub(crate) fn owed_after(&self, owed: Owed) -> Owed {
        let (_, still_owed) = owed.pay_from(self.limit.duration());
        let allowance = self.allowance(owed);
        let extra = self.played().saturating_sub(allowance);
        let extra_games = self
            .games
            .saturating_sub(allowance)
            .max(self.moved_date_games.min(extra));

        Owed {
            moved_date: still_owed.moved_date + extra_games,
            unsure: extra - extra_games,
        }
    }

    /// Lowers the limit at once. Play so far stays fine, plus `warning`, but
    /// never more than the day already had.
    pub(crate) fn lower_limit(&mut self, limit: DailyLimit, warning: Duration, owed: Owed) {
        let allowance = self.allowance(owed);
        self.kept = self.kept.max(allowance.min(self.played() + warning));
        self.limit = limit;
    }

    /// Adds the play of a later date that really belongs to this day.
    /// `owed` is `None` when this is the free day, where everything fits.
    pub(crate) fn absorb(&mut self, later: Day, owed: Option<Owed>) {
        if let Some(owed) = owed {
            self.moved_date_games += later.games.saturating_sub(self.left(owed));
        }
        self.games += later.games;
        for (apps, time) in later.unsure {
            self.add_unsure(apps, time);
        }
    }

    /// Gives back the time of an app that turned out not to be a game.
    pub(crate) fn clear_app(&mut self, app: &AppId) {
        let before = self.played();
        for (mut apps, time) in std::mem::take(&mut self.unsure) {
            apps.remove(app);
            if !apps.is_empty() {
                self.add_unsure(apps, time);
            }
        }
        // Without this, the time given back would count twice.
        self.kept = self.kept.saturating_sub(before - self.played());
    }
}
