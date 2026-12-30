//! Saving and loading the rules, blocking a day, and combining two systems.
#![allow(
    clippy::unwrap_used,
    reason = "a test should stop when something is wrong"
)]

mod common;

use anti_gaming_rules::{DailyLimit, Notice, Playing, TimeRules};
use common::*;
use jiff::{civil::Weekday, tz::TimeZone};
use proptest::{collection::vec, prelude::*};

fn save_and_load(rules: &TimeRules) -> TimeRules {
    serde_json::from_str(&serde_json::to_string(rules).unwrap()).unwrap()
}

/// Rules on day 1 with something in every field.
fn busy_rules() -> TimeRules {
    let mut rules = rules_on(1);
    game(&mut rules, 1, 50);
    play(&mut rules, 1, 30, &unsure("editor"));
    rules.check_date(at(1, 13, 0));
    rules.set_limit(limit(30), at(1, 13, 0));
    rules.set_limit(limit(45), at(1, 13, 0));
    rules.set_zone(TimeZone::get("Europe/Paris").unwrap(), at(1, 13, 0));
    rules.set_default_free_day(Weekday::Monday);
    rules.pick_next_free_day(Weekday::Sunday);
    left_on(&mut rules, 2);
    rules.block_today(false);
    rules
}

// Saving and loading

#[test]
fn nothing_is_lost_when_the_rules_are_saved_and_loaded() {
    let rules = busy_rules();

    assert_eq!(save_and_load(&rules), rules);
}

#[test]
fn a_saved_limit_that_breaks_the_rules_is_not_loaded() {
    let json = serde_json::to_string(&rules_on(1)).unwrap();
    assert!(json.contains(r#""limit":60"#));

    let edited = json.replace(r#""limit":60"#, r#""limit":600"#);

    assert!(serde_json::from_str::<TimeRules>(&edited).is_err());
}

// Blocking a day

#[test]
fn a_blocked_day_has_no_games_and_the_next_one_is_normal() {
    let mut rules = rules_on(1);

    // With no game open, there is nothing to tell.
    assert_eq!(rules.block_today(false), None);

    assert!(rules.games_are_blocked());
    assert!(!rules.can_start_game());
    assert_eq!(left_on(&mut rules, 2), Some(60));
    assert!(rules.can_start_game());
}

#[test]
fn a_block_holds_on_the_free_day_too() {
    let mut rules = rules_on(4);

    rules.block_today(false);

    assert_eq!(left(&rules), Some(0));
    assert!(!rules.can_start_game());
}

#[test]
fn an_open_game_can_be_saved_before_a_block() {
    let mut rules = rules_on(1);
    game(&mut rules, 1, 10);

    assert_eq!(rules.block_today(true), Some(Notice::SaveNow));

    assert_eq!(left(&rules), Some(5));
    assert!(!rules.can_start_game());
    assert_eq!(game(&mut rules, 1, 6), [Notice::TimeUp]);
}

#[test]
fn moving_the_date_does_not_end_a_block() {
    let mut rules = rules_on(1);
    rules.block_today(false);

    left_on(&mut rules, 2);
    rules.check_date(at(1, 13, 0));

    assert!(rules.games_are_blocked());
}

// Play that was counted without the shared file

#[test]
fn play_counted_apart_is_added_once() {
    let base = {
        let mut rules = rules_on(1);
        game(&mut rules, 1, 10);
        rules
    };
    let mut apart = base.clone();
    game(&mut apart, 1, 15);
    play(&mut apart, 1, 5, &unsure("editor"));
    let mut shared = base.clone();
    game(&mut shared, 1, 20);

    shared.add_play_since(&base, &apart);

    assert_eq!(shared.played_today(), mins(50));
    assert_eq!(left(&shared), Some(10));
}

#[test]
fn play_on_an_earlier_day_that_no_longer_fits_is_owed() {
    let base = rules_on(1);
    let mut apart = base.clone();
    game(&mut apart, 1, 40);
    let mut shared = base.clone();
    game(&mut shared, 1, 50);
    left_on(&mut shared, 2);

    shared.add_play_since(&base, &apart);

    assert_eq!(left(&shared), Some(30));
}

#[test]
fn play_on_a_day_the_other_system_was_off_goes_to_that_day() {
    let base = rules_on(1);
    let mut apart = base.clone();
    game(&mut apart, 2, 40);
    let mut shared = base.clone();
    left_on(&mut shared, 3);

    shared.add_play_since(&base, &apart);

    assert_eq!(left(&shared), Some(60));
    let played: Vec<_> = shared.played_by_day().map(|(_, time)| time).collect();
    assert_eq!(played, [mins(0), mins(40), mins(0)]);
}

#[test]
fn a_game_that_is_open_gets_a_save_warning_when_added_play_ends_the_time() {
    let base = rules_on(1);
    let mut apart = base.clone();
    game(&mut apart, 1, 30);
    let mut shared = base.clone();
    game(&mut shared, 1, 40);

    assert_eq!(shared.add_play_since(&base, &apart), Some(Notice::SaveNow));
    assert_eq!(left(&shared), Some(5));
}

// Connecting two systems that were both in use

#[test]
fn joining_adds_the_play_of_the_same_day() {
    let mut shared = rules_on(1);
    game(&mut shared, 1, 20);
    let mut alone = rules_on(1);
    game(&mut alone, 1, 30);

    shared.join(&alone, false);

    assert_eq!(left(&shared), Some(10));
}

#[test]
fn joining_keeps_the_lower_limit_on_either_side() {
    for (here, there) in [(30, 60), (60, 30)] {
        let mut shared = rules_on(1);
        shared.set_limit(limit(here), at(1, 12, 0));
        let mut alone = rules_on(1);
        alone.set_limit(limit(there), at(1, 12, 0));

        shared.join(&alone, false);

        assert_eq!(shared.limit(), limit(30));
        assert_eq!(left(&shared), Some(30));
    }
}

#[test]
fn joining_adds_what_is_owed() {
    let owing = |minutes| {
        let mut rules = rules_on(1);
        game(&mut rules, 2, minutes);
        // The date was a day ahead, so this joins the hour of day 1.
        rules.check_date(at(1, 13, 0));
        game(&mut rules, 1, 60);
        rules
    };
    let mut shared = owing(0);
    game(&mut shared, 1, 60);
    let mut alone = owing(20);
    game(&mut alone, 1, 40);

    shared.join(&alone, false);

    // 120 minutes on one day, so the next hour is gone.
    assert_eq!(left_on(&mut shared, 2), Some(0));
    assert_eq!(left_on(&mut shared, 3), Some(60));
}

#[test]
fn joining_a_new_system_keeps_what_the_old_one_still_owes() {
    let mut alone = rules_on(1);
    game(&mut alone, 1, 60);
    game(&mut alone, 2, 25);
    alone.check_date(at(1, 23, 0));
    left_on(&mut alone, 2);
    assert_eq!(left(&alone), Some(35));
    let mut shared = rules_on(2);

    shared.join(&alone, false);

    assert_eq!(left(&shared), Some(35));
}

#[test]
fn joining_keeps_the_shared_free_days_and_ends_waits() {
    let mut shared = rules_on(1);
    shared.set_default_free_day(Weekday::Sunday);
    let mut alone = rules_on(1);
    alone.pick_free_day(Weekday::Thursday).unwrap();
    for rules in [&mut shared, &mut alone] {
        rules.set_limit(limit(30), at(1, 12, 0));
        rules.set_limit(limit(60), at(1, 12, 0));
        rules.set_zone(TimeZone::UTC, at(1, 12, 0));
    }
    let free_days = (shared.free_day(), shared.next_free_day());

    shared.join(&alone, false);

    assert_eq!((shared.free_day(), shared.next_free_day()), free_days);
    assert_eq!(shared.limit_raise(), None);
    assert_eq!(shared.zone_change(), None);
}

fn some_day() -> impl Strategy<Value = (u32, Vec<(bool, u64)>)> {
    (0..=12u32, vec((any::<bool>(), 1..70u64), 0..5))
}

/// Plays through some days. Each has a limit to lower to, and then stretches
/// of a game (`true`) or an unsure app.
fn play_through(days: &[(u32, Vec<(bool, u64)>)]) -> TimeRules {
    let mut rules = rules_on(5);
    for (index, (steps, stretches)) in days.iter().enumerate() {
        let day = 5 + index as i64;
        left_on(&mut rules, day);
        for (is_game, minutes) in stretches {
            let playing = if *is_game {
                Playing::Game
            } else {
                unsure("editor")
            };
            rules.advance(at(day, 12, 0), mins(*minutes), &playing, false);
        }
        let lower = DailyLimit::from_minutes(steps * 5).unwrap();
        if *steps % 4 == 0 && lower < rules.limit() {
            rules.set_limit(lower, at(day, 12, 0));
        }
    }
    rules
}

proptest! {
    /// Two systems never have more time together than either had alone.
    #[test]
    fn joining_never_gives_time(
        mine in vec(some_day(), 1..12),
        theirs in vec(some_day(), 1..12),
    ) {
        let last = 5 + mine.len().max(theirs.len()) as i64;
        let mut shared = play_through(&mine);
        let mut alone = play_through(&theirs);
        left_on(&mut shared, last);
        left_on(&mut alone, last);
        let apart = (shared.time_left(), alone.time_left());

        shared.join(&alone, false);

        if let (Some(here), Some(there)) = apart {
            prop_assert!(shared.time_left().unwrap() <= here.min(there));
        }
    }

    #[test]
    fn saving_and_loading_never_changes_anything(days in vec(some_day(), 1..12)) {
        let rules = play_through(&days);
        prop_assert_eq!(save_and_load(&rules), rules);
    }
}
