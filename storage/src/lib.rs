//! Saved data.
//!
//! - [`Store`] keeps what the time rules remember, in a signed file that
//!   Windows and Ubuntu share. On a computer with one system, that system uses
//!   the file alone.
//! - [`History`] keeps the time in each app and site, in a database on each
//!   system.
//!
//! The service decides when to save, and tells this package which folders to
//! use and whether the drive is ready.

mod error;
mod file;
mod history;
mod key;
mod shared;
mod store;
mod totals;

pub use error::Error;
pub use history::{History, Mark, Use};
pub use key::{leave_key, take_key};
pub use store::{Drive, Folders, Store};
pub use totals::{System, Totals};
