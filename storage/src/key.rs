//! The secret key that signs the shared file.

use std::path::Path;

use hmac::{Hmac, KeyInit, Mac};
use sha2::Sha256;

use crate::{Error, file};

const FILE: &str = "signing.key";
const LENGTH: usize = 32;

/// It has no `Debug`, so it cannot end up in a log by accident.
pub(crate) struct Key([u8; LENGTH]);

impl Key {
    pub(crate) fn create(own_folder: &Path) -> Result<Self, Error> {
        let mut bytes = [0; LENGTH];
        getrandom::fill(&mut bytes)?;
        let key = Self(bytes);
        key.save(own_folder)?;
        Ok(key)
    }

    /// `None` if there is no key, or the file does not hold a whole one.
    pub(crate) fn load(folder: &Path) -> Result<Option<Self>, Error> {
        let text = file::read(&folder.join(FILE))?;
        Ok(text
            .and_then(|text| from_hex(text.trim_ascii()))
            .and_then(|bytes| bytes.try_into().ok())
            .map(Self))
    }

    fn save(&self, folder: &Path) -> Result<(), Error> {
        file::write(&folder.join(FILE), to_hex(&self.0).as_bytes())
    }

    /// The signature of some data. Only someone with the key can make it.
    pub(crate) fn sign(&self, data: &[u8]) -> String {
        to_hex(&self.mac(data).finalize().into_bytes())
    }

    pub(crate) fn fits(&self, data: &[u8], signature: &str) -> bool {
        from_hex(signature.as_bytes())
            .is_some_and(|signature| self.mac(data).verify_slice(&signature).is_ok())
    }

    fn mac(&self, data: &[u8]) -> Hmac<Sha256> {
        let mac = Hmac::<Sha256>::new_from_slice(&self.0).expect("HMAC takes any length");
        mac.chain_update(data)
    }
}

/// Leaves a copy of the key in the shared folder, for the other system.
pub fn leave_key(own_folder: &Path, shared_folder: &Path) -> Result<(), Error> {
    Key::load(own_folder)?
        .ok_or(Error::KeyMissing)?
        .save(shared_folder)
}

/// Takes the key that the other system left, and deletes it there. This also
/// replaces a lost key. No other saved data changes.
pub fn take_key(shared_folder: &Path, own_folder: &Path) -> Result<(), Error> {
    Key::load(shared_folder)?
        .ok_or(Error::KeyMissing)?
        .save(own_folder)?;
    forget(shared_folder)
}

pub(crate) fn forget(folder: &Path) -> Result<(), Error> {
    file::remove(&folder.join(FILE))
}

/// Two characters for each byte, such as `ff` for 255.
fn to_hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn from_hex(text: &[u8]) -> Option<Vec<u8>> {
    let digit = |character: u8| char::from(character).to_digit(16);
    let (pairs, []) = text.as_chunks::<2>() else {
        return None;
    };
    pairs
        .iter()
        .map(|[high, low]| u8::try_from(digit(*high)? * 16 + digit(*low)?).ok())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn signs_like_every_other_hmac_sha256() {
        // Computed with Python's hmac module.
        let key = Key([7; LENGTH]);

        let signature = key.sign(b"anti gaming");

        assert_eq!(
            signature,
            "f74f0a33161c693c9d5548b5e05d32349a0f75e061b90075b487dff6749d393b"
        );
        assert!(key.fits(b"anti gaming", &signature));
        assert!(!key.fits(b"anti gaminG", &signature));
        assert!(!key.fits(b"anti gaming", ""));
        assert!(!Key([8; LENGTH]).fits(b"anti gaming", &signature));
    }

    #[test]
    fn hex_goes_both_ways() {
        assert_eq!(to_hex(&[0, 10, 255]), "000aff");
        assert_eq!(from_hex(b"000aff"), Some(vec![0, 10, 255]));
        assert_eq!(from_hex(b"0"), None);
        assert_eq!(from_hex(b"+1"), None);
    }
}
