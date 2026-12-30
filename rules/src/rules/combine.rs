//! Putting together what two systems counted apart from each other.

use std::time::Duration;

use jiff::civil::Date;

use super::{Notice, TimeRules};
use crate::day::Day;

impl TimeRules {
    /// Adds the play that `copy` counted since it was the same as `base`.
    ///
    /// This is for one system that could not reach the shared file while the
    /// other one went on using it. Only play is added. The rules themselves
    /// stay as they are here.
    pub fn add_play_since(&mut self, base: &TimeRules, copy: &TimeRules) -> Option<Notice> {
        self.game_open |= copy.game_open;
        self.with_save_warning(|rules| {
            for day in copy.days() {
                let new = day.since(base.days().find(|old| old.date == day.date));
                if !new.played().is_zero() {
                    rules.add_day(new);
                }
            }
            rules.latest = rules.latest.max(copy.latest);
        })
    }

    /// Combines these rules with those of a system that counted on its own
    /// until now. Together they never give more play than apart.
    ///
    /// Play and time owed are added up, and the lower limit wins. The free days
    /// stay as they are here. Changes that wait 24 hours are cancelled.
    pub fn join(&mut self, other: &TimeRules, game_is_open: bool) -> Option<Notice> {
        self.game_open |= game_is_open;
        self.with_save_warning(|rules| {
            rules.limit_raise = None;
            rules.zone_change = None;
            if other.limit < rules.limit {
                let owed = rules.owed_on(rules.today());
                rules.limit = other.limit;
                rules.today.lower_limit(other.limit, Duration::ZERO, owed);
            }

            // Days from before these rules began only matter for what they left
            // owed. The later ones are added one by one.
            let first = rules.first_day();
            let owed = other.owed_on(first);
            rules.owed_at_start.games += owed.games;
            rules.owed_at_start.unsure += owed.unsure;
            for day in other.days() {
                rules.add_day(day.clone());
            }

            rules.blocked = rules.blocked.max(other.blocked);
            rules.confirmed = rules.confirmed.max(other.confirmed);
            rules.latest = rules.latest.max(other.latest);
        })
    }

    fn first_day(&self) -> Date {
        self.past.first().unwrap_or(&self.today).date
    }

    /// Adds play to its own day. Days that are no longer remembered are left out.
    fn add_day(&mut self, play: Day) {
        let date = play.date;
        if date < self.first_day() {
            return;
        }
        if date > self.today() {
            self.start_day(date);
        }
        let owed = self.owed_unless_free(date);
        let day = if date == self.today() {
            &mut self.today
        } else {
            let index = self.past.partition_point(|day| day.date < date);
            if self.past.get(index).is_none_or(|day| day.date != date) {
                self.past.insert(index, Day::new(date, play.limit));
            }
            &mut self.past[index]
        };
        day.combine(play, owed);
    }
}
