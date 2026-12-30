//! The 24-hour wait before a rule gets looser.

use jiff::{Timestamp, ToSpan};
use serde::{Deserialize, Serialize};

/// A change that was asked for, but has not started yet.
///
/// `T` is what will change, like a generic in TypeScript.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Wait<T> {
    pub to: T,
    since: Timestamp,
}

impl<T: PartialEq> Wait<T> {
    /// Asks for a change. A different change starts a new 24 hours. Asking for
    /// the same one again keeps the wait that is already running.
    pub(crate) fn ask(current: &mut Option<Self>, to: T, now: Timestamp) {
        if current.as_ref().is_none_or(|wait| wait.to != to) {
            *current = Some(Self { to, since: now });
        }
    }

    /// The change, if an online check shows that 24 hours have passed.
    pub(crate) fn finish(current: &mut Option<Self>, real: Timestamp) -> Option<T> {
        if let Some(wait) = current {
            // The clock was ahead when this was asked for.
            wait.since = wait.since.min(real);
        }
        current
            .take_if(|wait| wait.ends_at() <= real)
            .map(|wait| wait.to)
    }
}

impl<T> Wait<T> {
    /// The same wait, with the change written in another way.
    pub(crate) fn map<U>(self, change: impl FnOnce(T) -> U) -> Wait<U> {
        Wait {
            to: change(self.to),
            since: self.since,
        }
    }

    /// The earliest moment the change can start. It also needs an online check
    /// at or after this moment.
    pub fn ends_at(&self) -> Timestamp {
        // This only fails at the very end of the calendar, in the year 9999.
        self.since.checked_add(24.hours()).unwrap_or(Timestamp::MAX)
    }
}
