//! The history database, with real files in a temporary folder.
#![allow(
    clippy::unwrap_used,
    reason = "a test should stop when something is wrong"
)]

use std::{fs, time::Duration};

use anti_gaming_rules::AppId;
use anti_gaming_storage::{Error, History, Mark, Use};
use jiff::civil::{Date, date};
use tempfile::{TempDir, tempdir};

fn folder() -> TempDir {
    tempdir().unwrap()
}

fn mins(minutes: u64) -> Duration {
    Duration::from_secs(minutes * 60)
}

fn used(name: &str, mark: Mark, minutes: u64) -> Use {
    Use {
        app: AppId(name.to_lowercase()),
        name: name.to_owned(),
        mark,
        time: mins(minutes),
    }
}

fn day(day: i8) -> Date {
    date(2026, 12, day)
}

fn everything(history: &History) -> Vec<(Date, Use)> {
    history.between(Date::MIN, Date::MAX).unwrap()
}

#[test]
fn time_adds_up_for_each_app_and_day_and_is_still_there_later() {
    let folder = folder();
    let mut history = History::open(folder.path()).unwrap();
    let blur = used("Blur", Mark::Game, 10);
    let editor = used("Editor", Mark::Other, 15);
    history
        .add(day(1), &[blur.clone(), editor.clone()])
        .unwrap();
    history.add(day(1), std::slice::from_ref(&blur)).unwrap();
    history.add(day(2), std::slice::from_ref(&blur)).unwrap();
    drop(history);

    let history = History::open(folder.path()).unwrap();

    assert!(!history.started_over());
    assert_eq!(
        everything(&history),
        [
            (day(1), used("Blur", Mark::Game, 20)),
            (day(1), editor),
            (day(2), blur.clone())
        ]
    );
    assert_eq!(history.between(day(2), day(9)).unwrap(), [(day(2), blur)]);
}

#[test]
fn private_windows_share_one_line_without_a_site() {
    let folder = folder();
    let mut history = History::open(folder.path()).unwrap();

    for _ in 0..2 {
        let private = Use::private_window(Mark::Game, mins(5));
        history.add(day(1), &[private]).unwrap();
    }

    let expected = Use::private_window(Mark::Game, mins(10));
    assert_eq!(expected.name, "Private window");
    assert_eq!(everything(&history), [(day(1), expected)]);
}

#[test]
fn an_unsure_app_that_is_settled_changes_on_every_day() {
    let folder = folder();
    let mut history = History::open(folder.path()).unwrap();
    for number in 1..=2 {
        history
            .add(
                day(number),
                &[
                    used("Tool", Mark::Unsure, 10),
                    used("Another", Mark::Unsure, 1),
                ],
            )
            .unwrap();
    }
    history
        .add(day(2), &[used("Tool", Mark::Other, 5)])
        .unwrap();

    history
        .settle(&AppId("tool".to_owned()), Mark::Other)
        .unwrap();

    assert_eq!(
        everything(&history),
        [
            (day(1), used("Tool", Mark::Other, 10)),
            (day(1), used("Another", Mark::Unsure, 1)),
            (day(2), used("Tool", Mark::Other, 15)),
            (day(2), used("Another", Mark::Unsure, 1)),
        ]
    );
}

#[test]
fn time_on_a_date_that_was_ahead_moves_to_today() {
    let folder = folder();
    let mut history = History::open(folder.path()).unwrap();
    for number in 1..=3 {
        history
            .add(day(number), &[used("Blur", Mark::Game, 10)])
            .unwrap();
    }

    history.tidy(day(1), None).unwrap();

    assert_eq!(
        everything(&history),
        [(day(1), used("Blur", Mark::Game, 30))]
    );
}

#[test]
fn only_a_checked_date_deletes_days_older_than_a_year() {
    let folder = folder();
    let mut history = History::open(folder.path()).unwrap();
    let blur = used("Blur", Mark::Game, 10);
    for old in [date(2025, 12, 1), date(2025, 12, 2)] {
        history.add(old, std::slice::from_ref(&blur)).unwrap();
    }

    history.tidy(day(2), None).unwrap();
    assert_eq!(everything(&history).len(), 2);

    history.tidy(day(2), Some(day(2))).unwrap();
    assert_eq!(everything(&history), [(date(2025, 12, 2), blur)]);
}

#[test]
fn a_damaged_history_is_set_aside_and_a_new_one_starts() {
    let folder = folder();
    let path = folder.path().join("history.db");
    fs::write(&path, "this is not a database, it is just some text").unwrap();

    let mut history = History::open(folder.path()).unwrap();

    assert!(history.started_over());
    history.add(day(1), &[used("Blur", Mark::Game, 1)]).unwrap();
    assert_eq!(everything(&history).len(), 1);
    let damaged = fs::read(folder.path().join("history.damaged.db")).unwrap();
    assert!(damaged.starts_with(b"this is not"));
}

#[test]
fn damage_in_the_middle_of_the_file_is_noticed() {
    let folder = folder();
    let path = folder.path().join("history.db");
    let mut history = History::open(folder.path()).unwrap();
    history.add(day(1), &[used("Blur", Mark::Game, 1)]).unwrap();
    drop(history);
    let mut bytes = fs::read(&path).unwrap();
    bytes[5000..9000].fill(0xAA);
    fs::write(&path, bytes).unwrap();

    assert!(History::open(folder.path()).unwrap().started_over());
}

#[test]
fn an_older_app_leaves_a_newer_history_alone() {
    let folder = folder();
    let path = folder.path().join("history.db");
    drop(History::open(folder.path()).unwrap());
    // The version number is at byte 60 of every SQLite file.
    let mut bytes = fs::read(&path).unwrap();
    bytes[60..64].copy_from_slice(&99u32.to_be_bytes());
    fs::write(&path, &bytes).unwrap();

    assert!(matches!(
        History::open(folder.path()),
        Err(Error::NeedsUpdate)
    ));
    assert_eq!(fs::read(&path).unwrap(), bytes);
}
