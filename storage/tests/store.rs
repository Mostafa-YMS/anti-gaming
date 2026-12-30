//! The shared file on two make-believe systems, with real files in a temporary
//! folder.
#![allow(
    clippy::unwrap_used,
    reason = "a test should stop when something is wrong"
)]

use std::{fs, path::PathBuf, time::Duration};

use anti_gaming_rules::{DailyLimit, Notice, Playing};
use anti_gaming_storage::{Drive, Error, Folders, Store, System, leave_key, take_key};
use jiff::{
    Timestamp,
    civil::{Weekday, date},
    tz::TimeZone,
};
use tempfile::{TempDir, tempdir};

fn cairo() -> TimeZone {
    TimeZone::get("Africa/Cairo").unwrap()
}

/// Noon on a day of December 2026. The 4th is a Friday, the free day.
fn noon(day: i8) -> Timestamp {
    cairo()
        .to_timestamp(date(2026, 12, day).at(12, 0, 0, 0))
        .unwrap()
}

fn mins(minutes: u64) -> Duration {
    Duration::from_secs(minutes * 60)
}

fn limit(minutes: u32) -> DailyLimit {
    DailyLimit::from_minutes(minutes).unwrap()
}

/// One computer with two drives.
struct Computer(TempDir);

impl Computer {
    fn new() -> Self {
        let computer = Self(tempdir().unwrap());
        fs::create_dir(computer.windows_drive()).unwrap();
        fs::create_dir(computer.0.path().join("ubuntu")).unwrap();
        computer
    }

    fn windows_drive(&self) -> PathBuf {
        self.0.path().join("windows")
    }

    fn windows(&self) -> Folders {
        Folders {
            own: self.windows_drive(),
            shared: self.windows_drive().join("shared"),
        }
    }

    fn ubuntu(&self) -> Folders {
        Folders {
            own: self.0.path().join("ubuntu"),
            ..self.windows()
        }
    }

    fn ubuntu_alone(&self) -> Folders {
        let own = self.ubuntu().own;
        Folders {
            shared: own.join("shared"),
            own,
        }
    }

    /// Both systems set up on day 1, with nothing played.
    fn with_both_systems() -> Self {
        let computer = Self::new();
        Store::set_up(computer.windows(), System::Windows, noon(1), cairo()).unwrap();
        computer.give_key_to_ubuntu();
        Store::join(computer.ubuntu(), System::Ubuntu, noon(1), cairo(), false).unwrap();
        computer
    }

    fn give_key_to_ubuntu(&self) {
        leave_key(&self.windows().own, &self.windows().shared).unwrap();
        take_key(&self.ubuntu().shared, &self.ubuntu().own).unwrap();
    }

    fn start(&self, system: System, day: i8) -> Store {
        self.start_with(system, day, Drive::Ready)
    }

    fn start_with(&self, system: System, day: i8, drive: Drive) -> Store {
        let folders = match system {
            System::Windows => self.windows(),
            System::Ubuntu => self.ubuntu(),
        };
        let (mut store, _) =
            Store::open(folders, system, drive, noon(day), cairo(), false).unwrap();
        play(&mut store, day, 0);
        store
    }

    fn shared_file(&self) -> PathBuf {
        self.windows().shared.join("shared.json")
    }

    fn previous_file(&self) -> PathBuf {
        self.windows().shared.join("shared.previous.json")
    }

    fn delete_shared_files(&self) {
        fs::remove_file(self.shared_file()).unwrap();
        fs::remove_file(self.previous_file()).unwrap();
    }
}

/// Plays without saving.
fn play(store: &mut Store, day: i8, minutes: u64) {
    let rules = &mut store.rules;
    rules.advance(noon(day), Duration::ZERO, &Playing::Nothing, false);
    rules.advance(noon(day), mins(minutes), &Playing::Game, false);
}

fn play_and_save(store: &mut Store, day: i8, minutes: u64) {
    play(store, day, minutes);
    store.save(Drive::Ready, false).unwrap();
    assert!(store.problem().is_none(), "{:?}", store.problem());
}

fn left(store: &Store) -> Option<u64> {
    store.rules.time_left().map(|left| left.as_secs() / 60)
}

use System::{Ubuntu, Windows};

// One hour on two systems

#[test]
fn the_hour_goes_on_after_a_switch_to_the_other_system() {
    let computer = Computer::with_both_systems();

    play_and_save(&mut computer.start(Windows, 1), 1, 20);
    let mut ubuntu = computer.start(Ubuntu, 1);
    assert_eq!(left(&ubuntu), Some(40));
    play_and_save(&mut ubuntu, 1, 15);
    let windows = computer.start(Windows, 1);

    assert_eq!(left(&windows), Some(25));
    let day = date(2026, 12, 1);
    assert_eq!(windows.totals().on(day, Windows), mins(20));
    assert_eq!(windows.totals().on(day, Ubuntu), mins(15));
}

#[test]
fn a_lower_limit_counts_on_the_other_system_too() {
    let computer = Computer::with_both_systems();
    let mut windows = computer.start(Windows, 1);
    windows.rules.set_limit(limit(30), noon(1));
    windows.save(Drive::Ready, false).unwrap();

    assert_eq!(left(&computer.start(Ubuntu, 1)), Some(30));
}

#[test]
fn one_system_works_alone() {
    let computer = Computer::new();
    let alone = computer.ubuntu_alone();
    let mut ubuntu = Store::set_up(alone.clone(), Ubuntu, noon(1), cairo()).unwrap();
    play_and_save(&mut ubuntu, 1, 20);

    let (ubuntu, _) = Store::open(alone, Ubuntu, Drive::Ready, noon(1), cairo(), false).unwrap();

    assert_eq!(left(&ubuntu), Some(40));
    assert!(ubuntu.can_start_game());
    assert!(ubuntu.can_change_settings());
}

#[test]
fn setup_cannot_run_again_to_win_an_hour() {
    let computer = Computer::with_both_systems();
    let again = || Store::set_up(computer.windows(), Windows, noon(1), cairo());

    assert!(matches!(again(), Err(Error::AlreadySetUp)));
    computer.delete_shared_files();
    assert!(matches!(again(), Err(Error::AlreadySetUp)));
}

#[test]
fn setup_that_failed_can_be_tried_again() {
    let computer = Computer::new();
    let mut folders = computer.windows();
    folders.shared = computer.0.path().join("missing").join("shared");
    let set_up = || Store::set_up(folders.clone(), Windows, noon(1), cairo());

    assert!(matches!(set_up(), Err(Error::File { .. })));
    fs::create_dir(computer.0.path().join("missing")).unwrap();
    assert!(set_up().is_ok());
}

// Missing, edited and older files

#[test]
fn a_file_missing_at_the_start_blocks_games_until_the_next_day() {
    let computer = Computer::with_both_systems();
    let mut windows = computer.start(Windows, 1);
    windows.rules.set_limit(limit(30), noon(1));
    play_and_save(&mut windows, 1, 10);
    computer.delete_shared_files();

    let mut windows = computer.start(Windows, 1);
    assert!(windows.games_are_blocked());
    // Another restart does not help, on either system.
    assert!(computer.start(Windows, 1).games_are_blocked());
    assert!(computer.start(Ubuntu, 1).games_are_blocked());

    // The lower limit comes back from its own copy.
    play(&mut windows, 2, 0);
    assert!(!windows.games_are_blocked());
    assert_eq!(left(&windows), Some(30));
}

#[test]
fn an_edited_file_blocks_games() {
    let computer = Computer::with_both_systems();
    play_and_save(&mut computer.start(Windows, 1), 1, 50);
    for file in [computer.shared_file(), computer.previous_file()] {
        let text = fs::read_to_string(&file).unwrap();
        let edited = text.replace(r#""secs":3000"#, r#""secs":0"#);
        fs::write(&file, edited.replace(r#""limit":60"#, r#""limit":55"#)).unwrap();
    }

    let windows = computer.start(Windows, 1);

    assert!(windows.games_are_blocked());
    assert_eq!(windows.rules.played_today(), mins(50));
}

#[test]
fn an_older_file_put_back_blocks_games() {
    let computer = Computer::with_both_systems();
    let mut windows = computer.start(Windows, 1);
    let older = fs::read(computer.shared_file()).unwrap();
    for _ in 0..3 {
        play_and_save(&mut windows, 1, 10);
    }
    fs::write(computer.shared_file(), &older).unwrap();
    fs::write(computer.previous_file(), &older).unwrap();

    let windows = computer.start(Windows, 1);

    assert!(windows.games_are_blocked());
    assert_eq!(windows.rules.played_today(), mins(30));
}

#[test]
fn a_file_that_disappears_while_running_is_written_again() {
    let computer = Computer::with_both_systems();
    let mut windows = computer.start(Windows, 1);
    play_and_save(&mut windows, 1, 10);
    computer.delete_shared_files();

    play_and_save(&mut windows, 1, 10);

    assert!(!windows.games_are_blocked());
    assert_eq!(left(&computer.start(Ubuntu, 1)), Some(40));
}

#[test]
fn a_new_file_is_newer_than_saves_this_system_never_saw() {
    let computer = Computer::with_both_systems();
    let mut windows = computer.start(Windows, 1);
    for _ in 0..20 {
        play_and_save(&mut windows, 1, 1);
    }
    computer.delete_shared_files();
    let mut ubuntu = computer.start(Ubuntu, 1);
    play_and_save(&mut ubuntu, 2, 25);

    let windows = computer.start(Windows, 2);

    assert!(!windows.games_are_blocked());
    assert_eq!(left(&windows), Some(35));
}

// Power cuts

#[test]
fn a_damaged_file_falls_back_to_the_save_before_it() {
    let computer = Computer::with_both_systems();
    let mut windows = computer.start(Windows, 1);
    play_and_save(&mut windows, 1, 10);
    play_and_save(&mut windows, 1, 1);
    let text = fs::read(computer.shared_file()).unwrap();
    fs::write(computer.shared_file(), &text[..text.len() / 2]).unwrap();

    // Ubuntu never saw the last minute. Windows has it in its own copy.
    let ubuntu = computer.0.path().join("ubuntu");
    let ubuntu_copy = fs::read(ubuntu.join("last-copy.json")).unwrap();
    let windows = computer.start(Windows, 1);
    assert!(!windows.games_are_blocked());
    assert_eq!(left(&windows), Some(49));

    fs::write(computer.shared_file(), &text[..text.len() / 2]).unwrap();
    fs::write(ubuntu.join("last-copy.json"), ubuntu_copy).unwrap();
    let ubuntu = computer.start(Ubuntu, 1);
    assert!(!ubuntu.games_are_blocked());
    assert!(left(&ubuntu) <= Some(50));
}

#[test]
fn a_power_cut_between_the_two_renames_does_not_block_games() {
    let computer = Computer::with_both_systems();
    play_and_save(&mut computer.start(Windows, 1), 1, 10);
    fs::rename(computer.shared_file(), computer.previous_file()).unwrap();

    let windows = computer.start(Windows, 1);

    assert!(!windows.games_are_blocked());
    assert_eq!(left(&windows), Some(50));
}

// The drive cannot be used

#[test]
fn games_stay_blocked_until_the_drive_is_there() {
    let computer = Computer::with_both_systems();
    play_and_save(&mut computer.start(Windows, 1), 1, 10);

    let mut ubuntu = computer.start_with(Ubuntu, 1, Drive::Away);
    assert!(ubuntu.games_are_blocked());
    assert!(!ubuntu.can_start_game());
    assert!(!ubuntu.can_change_settings());
    assert!(matches!(ubuntu.problem(), Some(Error::DriveAway)));

    ubuntu.save(Drive::Ready, false).unwrap();
    assert!(!ubuntu.games_are_blocked());
    assert!(ubuntu.can_change_settings());
    assert_eq!(left(&ubuntu), Some(50));
}

#[test]
fn a_drive_that_is_not_connected_is_not_a_missing_file() {
    let computer = Computer::with_both_systems();
    let drive = computer.windows_drive();
    let elsewhere = computer.0.path().join("elsewhere");
    fs::rename(&drive, &elsewhere).unwrap();

    // The service thinks the drive is ready, but it is not there.
    let mut ubuntu = computer.start(Ubuntu, 1);
    assert!(ubuntu.games_are_blocked());
    assert!(matches!(ubuntu.problem(), Some(Error::File { .. })));
    assert!(!drive.exists());

    fs::rename(&elsewhere, &drive).unwrap();
    ubuntu.save(Drive::Ready, false).unwrap();
    assert!(!ubuntu.games_are_blocked());
}

#[test]
fn play_counted_while_the_drive_was_away_is_added_later() {
    let computer = Computer::with_both_systems();
    let mut ubuntu = computer.start(Ubuntu, 1);
    play(&mut ubuntu, 1, 15);
    ubuntu.save(Drive::Away, false).unwrap();
    drop(ubuntu);
    let mut windows = computer.start(Windows, 1);
    assert_eq!(left(&windows), Some(60));
    play_and_save(&mut windows, 1, 20);

    let mut ubuntu = computer.start(Ubuntu, 1);
    assert_eq!(left(&ubuntu), Some(25));
    // It is added only once.
    ubuntu.save(Drive::Ready, false).unwrap();
    let windows = computer.start(Windows, 1);
    assert_eq!(left(&windows), Some(25));
    let day = date(2026, 12, 1);
    assert_eq!(windows.totals().on(day, Ubuntu), mins(15));
    assert_eq!(windows.totals().on(day, Windows), mins(20));
}

#[test]
fn a_failed_write_keeps_the_play_for_later() {
    let computer = Computer::with_both_systems();
    let mut ubuntu = computer.start(Ubuntu, 1);
    play(&mut ubuntu, 1, 15);
    // A folder in the way makes only the write fail.
    let in_the_way = computer.windows().shared.join("shared.json.new");
    fs::create_dir(&in_the_way).unwrap();
    ubuntu.save(Drive::Ready, false).unwrap();
    assert!(ubuntu.problem().is_some());
    fs::remove_dir(&in_the_way).unwrap();

    play_and_save(&mut computer.start(Windows, 1), 1, 20);

    assert_eq!(left(&computer.start(Ubuntu, 1)), Some(25));
}

// The key

#[test]
fn a_lost_key_blocks_games_until_the_other_system_gives_it_again() {
    let computer = Computer::with_both_systems();
    play_and_save(&mut computer.start(Ubuntu, 1), 1, 10);
    fs::remove_file(computer.ubuntu().own.join("signing.key")).unwrap();

    let mut ubuntu = computer.start(Ubuntu, 1);
    assert!(ubuntu.games_are_blocked());
    assert!(matches!(ubuntu.problem(), Some(Error::KeyMissing)));

    computer.give_key_to_ubuntu();
    ubuntu.save(Drive::Ready, false).unwrap();
    assert!(!ubuntu.games_are_blocked());
    assert_eq!(left(&ubuntu), Some(50));
}

#[test]
fn the_key_is_gone_from_the_shared_folder_once_it_is_taken() {
    let computer = Computer::with_both_systems();

    assert!(!computer.windows().shared.join("signing.key").exists());
    let key = |folders: Folders| fs::read(folders.own.join("signing.key")).unwrap();
    assert_eq!(key(computer.windows()), key(computer.ubuntu()));
    assert!(matches!(
        take_key(&computer.ubuntu().shared, &computer.ubuntu().own),
        Err(Error::KeyMissing)
    ));
}

// Connecting two systems that were both in use

#[test]
fn a_system_that_was_alone_joins_with_its_data() {
    let computer = Computer::new();
    let mut windows = Store::set_up(computer.windows(), Windows, noon(1), cairo()).unwrap();
    windows.rules.pick_free_day(Weekday::Thursday).unwrap();
    play_and_save(&mut windows, 1, 20);
    let mut ubuntu = Store::set_up(computer.ubuntu_alone(), Ubuntu, noon(1), cairo()).unwrap();
    ubuntu.rules.set_limit(limit(45), noon(1));
    play_and_save(&mut ubuntu, 1, 15);
    computer.give_key_to_ubuntu();

    let join = || Store::join(computer.ubuntu(), Ubuntu, noon(1), cairo(), true).unwrap();
    let (ubuntu, notice) = join();

    assert_eq!(left(&ubuntu), Some(10));
    assert_eq!(notice, Some(Notice::HalfHourLeft));
    assert_eq!(ubuntu.rules.limit(), limit(45));
    assert_eq!(ubuntu.rules.free_day(), date(2026, 12, 3));
    // Joining again, or going on in Windows, does not add the play again.
    assert_eq!(left(&join().0), Some(10));
    let windows = computer.start(Windows, 1);
    assert_eq!(left(&windows), Some(10));
    let day = date(2026, 12, 1);
    assert_eq!(windows.totals().on(day, Windows), mins(20));
    assert_eq!(windows.totals().on(day, Ubuntu), mins(15));
}

#[test]
fn a_join_that_failed_changes_nothing() {
    let computer = Computer::new();
    Store::set_up(computer.windows(), Windows, noon(1), cairo()).unwrap();
    let mut ubuntu = Store::set_up(computer.ubuntu_alone(), Ubuntu, noon(1), cairo()).unwrap();
    play_and_save(&mut ubuntu, 1, 15);
    let join = || Store::join(computer.ubuntu(), Ubuntu, noon(1), cairo(), false);

    // Without the key from Windows, its file cannot be trusted.
    assert!(matches!(join(), Err(Error::NothingToJoin)));

    computer.give_key_to_ubuntu();
    let in_the_way = computer.windows().shared.join("shared.json.new");
    fs::create_dir(&in_the_way).unwrap();
    assert!(matches!(join(), Err(Error::File { .. })));
    fs::remove_dir(&in_the_way).unwrap();

    assert_eq!(left(&join().unwrap().0), Some(45));
}

// Later versions and old days

#[test]
fn a_file_from_a_newer_app_blocks_games_and_is_left_alone() {
    let computer = Computer::with_both_systems();
    // Signs a file the way a newer app would, with the same key.
    let key = fs::read_to_string(computer.windows().own.join("signing.key")).unwrap();
    let file = sign(&key, r#"{"format":99,"new":"things"}"#);
    fs::write(computer.shared_file(), &file).unwrap();

    let mut ubuntu = computer.start(Ubuntu, 1);
    ubuntu.save(Drive::Ready, false).unwrap();

    assert!(ubuntu.games_are_blocked());
    assert!(matches!(ubuntu.problem(), Some(Error::NeedsUpdate)));
    assert_eq!(fs::read_to_string(computer.shared_file()).unwrap(), file);
}

fn sign(key: &str, data: &str) -> String {
    use hmac::{Hmac, KeyInit, Mac};
    let key: Vec<u8> = (0..key.len())
        .step_by(2)
        .map(|at| u8::from_str_radix(&key[at..at + 2], 16).unwrap())
        .collect();
    let signature = Hmac::<sha2::Sha256>::new_from_slice(&key)
        .unwrap()
        .chain_update(data)
        .finalize()
        .into_bytes();
    let signature: String = signature.iter().map(|byte| format!("{byte:02x}")).collect();
    format!(r#"{{"signature":"{signature}","data":{data}}}"#)
}

#[test]
fn totals_follow_a_corrected_date_and_an_app_that_was_cleared() {
    let computer = Computer::with_both_systems();
    let mut windows = computer.start(Windows, 1);
    play_and_save(&mut windows, 1, 10);
    // The date is a day ahead, and an unsure app is used.
    let editor = anti_gaming_rules::AppId("editor".to_owned());
    let unsure = Playing::Unsure([editor.clone()].into());
    play_and_save(&mut windows, 2, 5);
    windows.rules.advance(noon(2), mins(7), &unsure, false);
    windows.save(Drive::Ready, false).unwrap();

    windows.rules.check_date(noon(1));
    windows.save(Drive::Ready, false).unwrap();
    assert_eq!(
        windows.totals().days().collect::<Vec<_>>(),
        [date(2026, 12, 1)]
    );
    assert_eq!(windows.totals().on(date(2026, 12, 1), Windows), mins(22));

    windows.rules.clear_app(&editor);
    windows.save(Drive::Ready, false).unwrap();
    assert_eq!(windows.totals().on(date(2026, 12, 1), Windows), mins(15));
}

#[test]
fn totals_are_kept_for_a_year() {
    let computer = Computer::with_both_systems();
    let mut windows = computer.start(Windows, 1);
    play_and_save(&mut windows, 1, 10);
    let next_year = |month, day| {
        cairo()
            .to_timestamp(date(2027, month, day).at(12, 0, 0, 0))
            .unwrap()
    };

    windows.rules.check_date(next_year(12, 1));
    windows.save(Drive::Ready, false).unwrap();
    assert_eq!(windows.totals().days().count(), 1);

    windows.rules.check_date(next_year(12, 2));
    windows.save(Drive::Ready, false).unwrap();
    assert_eq!(windows.totals().days().count(), 0);
}
