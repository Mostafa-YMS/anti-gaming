//! The daily limit: 0 to 60 minutes, in steps of 5.

use std::{fmt, time::Duration};

use anti_gaming_shared::MAX_DAILY_MINUTES;
use serde::{Deserialize, Serialize};

const STEP: u32 = 5;

/// How much play a normal day has.
///
/// The number inside is private, so a limit that breaks the rules cannot be
/// created anywhere else in the code. Loading a saved one checks it again.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(try_from = "u32", into = "u32")]
pub struct DailyLimit(u32);

impl DailyLimit {
    pub const MAX: Self = Self(MAX_DAILY_MINUTES);

    /// `None` if the minutes are above 60 or not a step of 5.
    pub fn from_minutes(minutes: u32) -> Option<Self> {
        (minutes <= MAX_DAILY_MINUTES && minutes.is_multiple_of(STEP)).then_some(Self(minutes))
    }

    pub fn minutes(self) -> u32 {
        self.0
    }

    pub(crate) fn duration(self) -> Duration {
        Duration::from_secs(u64::from(self.0) * 60)
    }
}

impl TryFrom<u32> for DailyLimit {
    type Error = String;

    fn try_from(minutes: u32) -> Result<Self, String> {
        Self::from_minutes(minutes).ok_or_else(|| format!("{minutes} minutes is not a valid limit"))
    }
}

impl From<DailyLimit> for u32 {
    fn from(limit: DailyLimit) -> u32 {
        limit.0
    }
}

impl fmt::Display for DailyLimit {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} minutes", self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_steps_of_five_up_to_sixty_are_allowed() {
        let allowed: Vec<u32> = (0..=200)
            .filter(|minutes| DailyLimit::from_minutes(*minutes).is_some())
            .collect();

        assert_eq!(allowed, [0, 5, 10, 15, 20, 25, 30, 35, 40, 45, 50, 55, 60]);
    }
}
