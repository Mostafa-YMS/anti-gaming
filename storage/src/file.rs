//! Reading and writing whole files.

use std::{
    ffi::OsString,
    fs::{self, File},
    io::{self, Write},
    path::Path,
};

use crate::Error;

/// Adds the path to an error, because "access denied" alone says too little.
pub(crate) fn at<T>(path: &Path, result: io::Result<T>) -> Result<T, Error> {
    result.map_err(|source| Error::File {
        path: path.to_owned(),
        source,
    })
}

/// `None` if there is no such file.
pub(crate) fn read(path: &Path) -> Result<Option<Vec<u8>>, Error> {
    match fs::read(path) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        result => at(path, result).map(Some),
    }
}

/// Replaces a file in one step, so a power cut never leaves half of it.
pub(crate) fn write(path: &Path, bytes: &[u8]) -> Result<(), Error> {
    replace(path, bytes, || Ok(()))
}

/// Like [`write`], and runs `before_swap` once the new file is safely on the
/// disk but not in place yet.
pub(crate) fn replace(
    path: &Path,
    bytes: &[u8],
    before_swap: impl FnOnce() -> Result<(), Error>,
) -> Result<(), Error> {
    let mut new = OsString::from(path);
    new.push(".new");
    let new = Path::new(&new);

    let mut file = at(new, File::create(new))?;
    at(new, file.write_all(bytes))?;
    // Without this, the system may still hold the data only in memory.
    at(new, file.sync_all())?;
    drop(file); // Windows does not rename a file that is open.

    before_swap()?;
    rename(new, path)
}

pub(crate) fn rename(from: &Path, to: &Path) -> Result<(), Error> {
    at(to, fs::rename(from, to))?;
    // On Linux the new name has to reach the disk too. Windows has no such step.
    #[cfg(unix)]
    if let Some(folder) = to.parent() {
        at(
            folder,
            File::open(folder).and_then(|folder| folder.sync_all()),
        )?;
    }
    Ok(())
}

pub(crate) fn remove(path: &Path) -> Result<(), Error> {
    match fs::remove_file(path) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        result => at(path, result),
    }
}
