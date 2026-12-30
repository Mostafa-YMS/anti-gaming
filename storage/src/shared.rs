//! The signed file that both systems use, and the save before it.

use std::{fs, io, path::Path};

use anti_gaming_rules::TimeRules;
use serde::{Deserialize, Serialize};
use serde_json::value::RawValue;

use crate::{Error, Totals, file, key::Key};

const FILE: &str = "shared.json";
const PREVIOUS: &str = "shared.previous.json";

/// Goes up when an older app could not read the files any more.
pub(crate) const FORMAT: u32 = 1;

/// Everything that both systems need to know.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct State {
    pub(crate) rules: TimeRules,
    pub(crate) totals: Totals,
}

/// One save. A higher number is newer, no matter which system made it.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct Save {
    pub(crate) number: u64,
    pub(crate) state: State,
}

impl Save {
    /// Compares what is saved. The rules also hold a little that is not.
    pub(crate) fn is_same_as(&self, other: &Save) -> Result<bool, Error> {
        Ok(self.number == other.number && to_json(self)? == to_json(other)?)
    }
}

/// Saved data with its format number, which is read first.
#[derive(Serialize)]
struct Versioned<'a, T> {
    format: u32,
    #[serde(flatten)]
    data: &'a T,
}

#[derive(Deserialize)]
struct Format {
    format: u32,
}

/// What is really in the file. `data` stays plain text here, because the
/// signature is for exactly those characters.
#[derive(Serialize, Deserialize)]
struct Signed {
    signature: String,
    data: Box<RawValue>,
}

pub(crate) fn to_json<T: Serialize>(data: &T) -> Result<String, Error> {
    Ok(serde_json::to_string(&Versioned {
        format: FORMAT,
        data,
    })?)
}

/// `None` if this is not our data, for example because it is cut off.
pub(crate) fn from_json<T: for<'de> Deserialize<'de>>(json: &[u8]) -> Result<Option<T>, Error> {
    match serde_json::from_slice::<Format>(json) {
        Ok(Format { format }) if format > FORMAT => Err(Error::NeedsUpdate),
        Ok(_) => Ok(serde_json::from_slice(json).ok()),
        Err(_) => Ok(None),
    }
}

/// What the shared folder holds.
pub(crate) struct Found {
    /// The newest save with a good signature.
    pub(crate) newest: Option<Save>,
    /// Whether the main file is good, so it can become the save before.
    main_is_good: bool,
}

pub(crate) fn read(folder: &Path, key: &Key) -> Result<Found, Error> {
    let open = |name| -> Result<Option<Save>, Error> {
        match file::read(&folder.join(name))? {
            Some(bytes) => check(&bytes, key),
            None => Ok(None),
        }
    };
    let main = open(FILE)?;
    let previous = open(PREVIOUS)?;
    Ok(Found {
        main_is_good: main.is_some(),
        newest: main
            .into_iter()
            .chain(previous)
            .max_by_key(|save| save.number),
    })
}

/// `None` if the file is damaged, or was not signed with this key.
fn check(bytes: &[u8], key: &Key) -> Result<Option<Save>, Error> {
    let Ok(signed) = serde_json::from_slice::<Signed>(bytes) else {
        return Ok(None);
    };
    let data = signed.data.get().as_bytes();
    if key.fits(data, &signed.signature) {
        from_json(data)
    } else {
        Ok(None)
    }
}

/// Makes the shared folder, but not the one above it. If that is missing too,
/// the drive is not there, and nothing should be written in its place.
pub(crate) fn make_folder(folder: &Path) -> Result<(), Error> {
    match fs::create_dir(folder) {
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => Ok(()),
        result => file::at(folder, result),
    }
}

pub(crate) fn write(folder: &Path, key: &Key, save: &Save, found: &Found) -> Result<(), Error> {
    make_folder(folder)?;
    let data = to_json(save)?;
    let signed = Signed {
        signature: key.sign(data.as_bytes()),
        data: RawValue::from_string(data)?,
    };
    let main = folder.join(FILE);
    file::replace(&main, &serde_json::to_vec(&signed)?, || {
        // A damaged file must not replace a good save before it.
        if found.main_is_good {
            file::rename(&main, &folder.join(PREVIOUS))?;
        }
        Ok(())
    })
}

pub(crate) fn exists(folder: &Path) -> bool {
    [FILE, PREVIOUS]
        .iter()
        .any(|name| folder.join(name).exists())
}
