//! Proptest makes up hundreds of random days and looks for one that breaks a
//! rule. When it finds one, it prints the smallest example that still fails.
#![allow(
    clippy::unwrap_used,
    reason = "a test should stop when something is wrong"
)]

mod common;

use anti_gaming_rules::{Playing, TimeRules};
use common::*;
use jiff::civil::Weekday;
use proptest::{collection::vec, prelude::*};

#[derive(Debug, Clone)]
enum Step {
    /// Play for some minutes with the clock this many days ahead.
    Game {
        minutes: u64,
        days_ahead: i64,
    },
    Unsure {
        minutes: u64,
    },
    Lower(u32),
    FreeDay(i8),
    NextFreeDay(i8),
    DefaultFreeDay(i8),
    ClearApp,
}

fn step(days_ahead: std::ops::RangeInclusive<i64>) -> impl Strategy<Value = Step> {
    prop_oneof![
        4 => (1..90u64, days_ahead)
            .prop_map(|(minutes, days_ahead)| Step::Game { minutes, days_ahead }),
        2 => (1..200u64).prop_map(|minutes| Step::Unsure { minutes }),
        1 => (0..=12u32).prop_map(|steps| Step::Lower(steps * 5)),
        1 => (1..=7i8).prop_map(Step::FreeDay),
        1 => (1..=7i8).prop_map(Step::NextFreeDay),
        1 => (1..=7i8).prop_map(Step::DefaultFreeDay),
        1 => Just(Step::ClearApp),
    ]
}

fn to_weekday(number: i8) -> Weekday {
    Weekday::from_monday_one_offset(number).unwrap()
}

/// Plays in one long stretch, which is much faster than minute by minute.
fn play_at_once(rules: &mut TimeRules, day: i64, minutes: u64, playing: &Playing) {
    left_on(rules, day);
    rules.advance(
        at(day, 12, 0),
        mins(minutes),
        playing,
        *playing == Playing::Game,
    );
}

/// Does one step, and gives the minutes of games that were really played.
fn run(rules: &mut TimeRules, day: i64, step: &Step) -> u64 {
    match step {
        Step::Game {
            minutes,
            days_ahead,
        } => {
            left_on(rules, day + days_ahead);
            let before = rules.played_today();
            play_at_once(rules, day + days_ahead, *minutes, &Playing::Game);
            return (rules.played_today() - before).as_secs() / 60;
        }
        Step::Unsure { minutes } => {
            play_at_once(rules, day, *minutes, &unsure("editor"));
        }
        Step::Lower(minutes) => {
            let lower = limit(*minutes).min(rules.limit());
            rules.set_limit(lower, at(day, 12, 0));
        }
        Step::FreeDay(weekday) => {
            // Many picks are refused, which is fine here.
            let _ = rules.pick_free_day(to_weekday(*weekday));
        }
        Step::NextFreeDay(weekday) => rules.pick_next_free_day(to_weekday(*weekday)),
        Step::DefaultFreeDay(weekday) => rules.set_default_free_day(to_weekday(*weekday)),
        Step::ClearApp => rules.clear_app(&app("editor")),
    }
    0
}

proptest! {
    /// With a correct clock, a week never has more than one day over an hour.
    #[test]
    fn only_one_day_a_week_goes_over_an_hour(days in vec(vec(step(0..=0), 0..6), 1..22)) {
        let mut rules = rules_on(5);
        let mut over = [0; 4];

        for (index, steps) in days.iter().enumerate() {
            let day = 5 + index as i64;
            left_on(&mut rules, day);
            let games: u64 = steps.iter().map(|step| run(&mut rules, day, step)).sum();
            if games > 60 {
                over[index / 7] += 1;
            }
        }

        prop_assert!(over.iter().all(|days| *days <= 1), "{over:?}");
    }

    /// Moving the date forward never wins time. Once everything is paid back,
    /// games got at most an hour for each real day.
    #[test]
    fn a_moved_date_never_wins_time(
        days in vec(vec((1..90u64, 0..=5i64), 0..5), 1..15),
    ) {
        let mut rules = rules_on(1);
        let mut day = 1;
        let mut games = 0;

        for steps in &days {
            // The free day has no limit, so it is left out of the count.
            if left_on(&mut rules, day).is_none() {
                day += 1;
                continue;
            }
            for (minutes, days_ahead) in steps {
                let step = Step::Game { minutes: *minutes, days_ahead: *days_ahead };
                games += run(&mut rules, day, &step);
            }
            rules.check_date(at(day, 23, 0));
            // Also use up any time left to save.
            games += run(&mut rules, day, &Step::Game { minutes: 10, days_ahead: 0 });
            day += 1;
        }
        while left_on(&mut rules, day) != Some(60) {
            day += 1;
        }

        prop_assert!(games <= 60 * (day as u64 - 1), "{games} minutes before day {day}");
    }

    /// Whatever happens, playing never adds time to the day.
    #[test]
    fn playing_never_adds_time(steps in vec(step(0..=0), 0..20), minutes in 1..100u64) {
        let mut rules = rules_on(5);
        for step in &steps {
            run(&mut rules, 5, step);
        }

        let before = left(&rules);
        for playing in [Playing::Nothing, Playing::Game, unsure("editor")] {
            play_at_once(&mut rules, 5, minutes, &playing);
            prop_assert!(left(&rules) <= before);
        }
    }

    /// Dropping old days after an online check changes nothing the user sees.
    #[test]
    fn online_checks_do_not_change_an_honest_day(
        days in vec(vec(step(0..=0), 0..4), 1..30),
    ) {
        let mut checked = rules_on(5);
        let mut offline = checked.clone();

        for (index, steps) in days.iter().enumerate() {
            let day = 5 + index as i64;
            left_on(&mut checked, day);
            checked.check_date(at(day, 12, 0));
            left_on(&mut offline, day);
            for step in steps {
                run(&mut checked, day, step);
                run(&mut offline, day, step);
            }
            prop_assert_eq!(checked.time_left(), offline.time_left());
            prop_assert_eq!(checked.free_day(), offline.free_day());
            prop_assert_eq!(checked.next_free_day(), offline.next_free_day());
        }
    }
}
