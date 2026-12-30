//! The time rules, and nothing else.
//!
//! This package never reads the clock, a file or the internet. The service
//! tells it what time it is and what is being played, and it answers how much
//! time is left. That is why the tests can try any date.

mod calendar;
mod day;
mod limit;
mod rules;
mod saved;
mod wait;

pub use day::AppId;
pub use limit::DailyLimit;
pub use rules::{FreeDayError, Notice, Playing, TimeRules};
pub use wait::Wait;
