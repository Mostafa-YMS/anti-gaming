use std::{io, path::PathBuf};

/// Why something could not be saved or loaded.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("the drive with the shared file is not ready")]
    DriveAway,
    #[error("the signing key is missing, so setup has to run again")]
    KeyMissing,
    #[error("a newer version of the app made this file, so this one needs an update")]
    NeedsUpdate,
    #[error("the app is already set up here")]
    AlreadySetUp,
    #[error("there is no shared file to join, or its key does not fit")]
    NothingToJoin,
    #[error("could not use {path}")]
    File { path: PathBuf, source: io::Error },
    #[error("could not turn the data into JSON")]
    Json(#[from] serde_json::Error),
    #[error("the history database failed")]
    Database(#[from] rusqlite::Error),
    #[error("the system gave no random numbers for a key")]
    Random(#[from] getrandom::Error),
}
