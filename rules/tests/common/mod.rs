//! Small helpers so the tests read like the rules themselves.
#![allow(dead_code, reason = "each test file uses only some of these")]
#![allow(
    clippy::unwrap_used,
    reason = "a test should stop when something is wrong"
)]

use std::time::Duration;

use anti_gaming_rules::{AppId, DailyLimit, Notice, Playing, TimeRules};
use jiff::{Timestamp, civil::date, tz::TimeZone};

pub fn cairo() -> TimeZone {
    TimeZone::get("Africa/Cairo").unwrap()
}

/// A moment in Cairo. December 2026 starts on a Tuesday, so the 5th, 12th, 19th
/// and 26th are Saturdays. Days above 31 go on into January.
pub fn at(day: i64, hour: i8, minute: i8) -> Timestamp {
    let date = date(2026, 12, 1) + jiff::Span::new().days(day - 1);
    cairo().to_timestamp(date.at(hour, minute, 0, 0)).unwrap()
}

pub fn mins(minutes: u64) -> Duration {
    Duration::from_secs(minutes * 60)
}

pub fn limit(minutes: u32) -> DailyLimit {
    DailyLimit::from_minutes(minutes).unwrap()
}

pub fn app(name: &str) -> AppId {
    AppId(name.to_owned())
}

pub fn unsure(name: &str) -> Playing {
    Playing::Unsure([app(name)].into())
}

/// Rules with a limit of 60, set up at noon. Friday is the free day, so the 4th,
/// 11th, 18th and 25th have no limit unless a test changes that.
pub fn rules_on(day: i64) -> TimeRules {
    TimeRules::new(at(day, 12, 0), cairo(), DailyLimit::MAX)
}

/// Uses something for some minutes, at noon of a day.
pub fn play(rules: &mut TimeRules, day: i64, minutes: u64, playing: &Playing) -> Vec<Notice> {
    // Opens the day first, so that all of the time lands in it.
    let game_open = *playing == Playing::Game;
    rules.advance(at(day, 12, 0), Duration::ZERO, &Playing::Nothing, game_open);
    (0..minutes)
        .flat_map(|_| rules.advance(at(day, 12, 0), mins(1), playing, game_open))
        .collect()
}

pub fn game(rules: &mut TimeRules, day: i64, minutes: u64) -> Vec<Notice> {
    play(rules, day, minutes, &Playing::Game)
}

/// The minutes left when a day begins. `None` on the free day.
pub fn left_on(rules: &mut TimeRules, day: i64) -> Option<u64> {
    rules.advance(at(day, 12, 0), Duration::ZERO, &Playing::Nothing, false);
    left(rules)
}

pub fn left(rules: &TimeRules) -> Option<u64> {
    rules.time_left().map(|left| left.as_secs() / 60)
}
