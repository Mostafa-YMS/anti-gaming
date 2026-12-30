//! How much was played on each day, on each system.

use std::{collections::BTreeMap, time::Duration};

use anti_gaming_rules::TimeRules;
use jiff::{ToSpan, civil::Date};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum System {
    Windows,
    Ubuntu,
}

/// Daily play for a year, in clear games and unsure apps together.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Totals(BTreeMap<Date, BTreeMap<System, Duration>>);

impl Totals {
    pub fn on(&self, day: Date, system: System) -> Duration {
        self.0
            .get(&day)
            .and_then(|systems| systems.get(&system))
            .copied()
            .unwrap_or_default()
    }

    /// Days with play, oldest first.
    pub fn days(&self) -> impl Iterator<Item = Date> {
        self.0.keys().copied()
    }

    /// Follows the time rules. They only know the play of both systems
    /// together, and only `this` system is running, so what the other one did
    /// not play was played here.
    pub(crate) fn follow(&mut self, rules: &TimeRules, this: System) {
        // The date was ahead, and the rules moved the play back to today.
        for (_, systems) in self.0.split_off(&day_after(rules.today())) {
            let today = self.0.entry(rules.today()).or_default();
            for (system, time) in systems {
                *today.entry(system).or_default() += time;
            }
        }
        for (day, played) in rules.played_by_day() {
            let systems = self.0.entry(day).or_default();
            let mut here = played;
            for (_, time) in systems.iter_mut().filter(|(system, _)| **system != this) {
                // Time given back can be more than what was played here.
                *time = here.min(*time);
                here -= *time;
            }
            systems.insert(this, here);
            systems.retain(|_, time| !time.is_zero());
        }
        self.0.retain(|_, systems| !systems.is_empty());

        // A wrong date must not delete a year, so this waits for a checked one.
        if let Some(day) = rules.confirmed_day() {
            self.0 = self.0.split_off(&a_year_before(day));
        }
    }

    /// Takes over the days that this system counted while it was on its own.
    pub(crate) fn add_own(&mut self, own: &Totals, this: System) {
        for (day, systems) in &own.0 {
            if let Some(time) = systems.get(&this) {
                let known = self.0.entry(*day).or_default().entry(this).or_default();
                *known = (*known).max(*time);
            }
        }
    }
}

pub(crate) fn a_year_before(day: Date) -> Date {
    day.saturating_sub(1.year())
}

fn day_after(day: Date) -> Date {
    day.saturating_add(1.day())
}
