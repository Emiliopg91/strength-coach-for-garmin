//! Text entries of the system keyring. Windows limits how much each of them holds, less than a
//! Garmin Connect token takes, so there a value is split in as many entries as it needs.

use keyring::{Entry, Error, Result};

use crate::utils::constants;

/// An entry of the app in the system keyring.
pub struct Credential {
    user: String,
}

impl Credential {
    pub fn new(user: impl Into<String>) -> Self {
        Self { user: user.into() }
    }

    pub fn delete_if_present(&self) -> Result<()> {
        match self.delete() {
            Err(Error::NoEntry) => Ok(()),
            res => res,
        }
    }
}

#[cfg(not(windows))]
impl Credential {
    fn entry(&self) -> Result<Entry> {
        Entry::new(&constants::APP_NAME, &self.user)
    }

    pub fn get(&self) -> Result<String> {
        self.entry()?.get_password()
    }

    pub fn set(&self, value: &str) -> Result<()> {
        self.entry()?.set_password(value)
    }

    pub fn delete(&self) -> Result<()> {
        self.entry()?.delete_credential()
    }
}

#[cfg(windows)]
impl Credential {
    /// Entry of the part `index` of the value. The first one is named as the credential.
    fn part(&self, index: usize) -> Result<Entry> {
        if index == 0 {
            Entry::new(&constants::APP_NAME, &self.user)
        } else {
            Entry::new(&constants::APP_NAME, &format!("{}#{index}", self.user))
        }
    }

    /// Number of parts stored, 0 if there is no value.
    fn stored_parts(&self) -> Result<usize> {
        match self.part(0)?.get_secret() {
            Ok(first) => Ok(parts::count(&first)),
            Err(Error::NoEntry) => Ok(0),
            Err(e) => Err(e),
        }
    }

    pub fn get(&self) -> Result<String> {
        let first = self.part(0)?.get_secret()?;
        let mut stored = vec![first];
        for index in 1..parts::count(&stored[0]) {
            stored.push(self.part(index)?.get_secret()?);
        }
        String::from_utf8(parts::join(&stored)).map_err(|e| Error::BadEncoding(e.into_bytes()))
    }

    pub fn set(&self, value: &str) -> Result<()> {
        let old = self.stored_parts()?;
        let new = parts::split(value.as_bytes())
            .ok_or_else(|| Error::TooLong("value".into(), parts::MAX_VALUE_SIZE as u32))?;

        // The first one last, as it tells how many there are
        for (index, part) in new.iter().enumerate().rev() {
            self.part(index)?.set_secret(part)?;
        }
        for index in new.len()..old {
            let _ = self.part(index)?.delete_credential();
        }
        Ok(())
    }

    pub fn delete(&self) -> Result<()> {
        for index in 1..self.stored_parts()? {
            let _ = self.part(index)?.delete_credential();
        }
        self.part(0)?.delete_credential()
    }
}

/// Split of a value in parts that fit in an entry of the Windows Credential Manager. The first byte
/// of the first part is how many there are.
#[cfg(any(windows, test))]
pub(crate) mod parts {
    /// `CRED_MAX_CREDENTIAL_BLOB_SIZE`
    pub const MAX_PART_SIZE: usize = 5 * 512;
    pub const MAX_VALUE_SIZE: usize = u8::MAX as usize * MAX_PART_SIZE - 1;

    /// `None` if `value` doesn't fit in the parts a byte can count.
    pub fn split(value: &[u8]) -> Option<Vec<Vec<u8>>> {
        let count = (value.len() + 1).div_ceil(MAX_PART_SIZE);
        let counted = [&[u8::try_from(count).ok()?], value].concat();
        Some(counted.chunks(MAX_PART_SIZE).map(<[u8]>::to_vec).collect())
    }

    /// Number of parts of the value whose first part is `first`.
    pub fn count(first: &[u8]) -> usize {
        first.first().copied().unwrap_or_default().into()
    }

    pub fn join(parts: &[Vec<u8>]) -> Vec<u8> {
        parts.concat().split_off(1)
    }
}
