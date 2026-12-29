use std::path::PathBuf;

use thiserror::Error;

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Error, Debug)]
pub enum Error {
    #[error("Could not retrieve home directory.")]
    NoHomeDir,
}

/// Gets the home directory path from the environment.
///
/// Calls [`std::env::home_dir`].
///
/// # Errors
///
/// Returns [`Error::NoHomeDir`] if call to [`std::env::home_dir`] fails.
pub fn home_dir() -> Result<PathBuf> {
    std::env::home_dir().ok_or(Error::NoHomeDir)
}

/// Set home directory to given `path`.
///
/// Currently only for tests.
#[cfg(test)]
pub fn set_home_dir(path: &std::path::Path) {
    std::env::set_var("HOME", path);
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)] // ok for tests

    use std::path::PathBuf;
    use std::str::FromStr;

    use super::home_dir;
    use super::set_home_dir;

    #[test]
    fn test_set_and_get() {
        let expected_home_dir = PathBuf::from_str("/tmp").unwrap();
        set_home_dir(&expected_home_dir);
        let home_dir = home_dir().unwrap();
        assert_eq!(expected_home_dir, home_dir);
    }
}
