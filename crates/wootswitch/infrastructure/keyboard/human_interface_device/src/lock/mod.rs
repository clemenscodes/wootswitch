pub mod path;

use crate::error::KeyboardError;
use crate::lock::path::LockPath;
use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use std::fs::{File, OpenOptions};
use std::io;

#[derive(Debug)]
pub(crate) struct KeyboardLock {
    file: File,
}

impl Layer for KeyboardLock {
    type Layer = InfrastructureLayer;
}

impl TryFrom<&LockPath> for KeyboardLock {
    type Error = KeyboardError;

    fn try_from(lock_path: &LockPath) -> Result<Self, Self::Error> {
        OpenOptions::new()
            .create(true)
            .truncate(false)
            .write(true)
            .open(lock_path.path())
            .and_then(Self::try_lock_file)
            .map_err(|error| KeyboardError::Lock {
                lock_path: lock_path.clone(),
                error,
            })
    }
}

impl KeyboardLock {
    fn try_lock_file(file: File) -> io::Result<Self> {
        file.lock().map(|()| Self { file })
    }

    fn report_error(unlock_outcome: io::Result<()>) {
        if let Err(error) = unlock_outcome {
            eprintln!("Failed to unlock the keyboard: {error}");
        }
    }
}

impl Drop for KeyboardLock {
    fn drop(&mut self) {
        let unlock_outcome = self.file.unlock();
        Self::report_error(unlock_outcome);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::env::temp_dir;
    use std::ffi::OsString;
    use std::fs::{TryLockError, create_dir_all};

    mod fixture {
        use super::*;

        pub(super) fn lock_path_factory(directory_name: &str) -> LockPath {
            let directory = temp_dir().join(directory_name);
            LockPath::from(Some(OsString::from(directory)))
        }
    }

    #[test]
    fn a_lock_excludes_every_other_until_it_is_dropped() {
        let lock_path = fixture::lock_path_factory("wootswitch_lock");
        create_dir_all(lock_path.path().parent().unwrap()).unwrap();

        let keyboard_lock = KeyboardLock::try_from(&lock_path).unwrap();
        let file = File::open(lock_path.path()).unwrap();
        let lock_outcome = file.try_lock();
        drop(keyboard_lock);
        let unlock_outcome = file.try_lock();

        assert!(matches!(lock_outcome, Err(TryLockError::WouldBlock)));
        assert!(unlock_outcome.is_ok());
    }

    #[test]
    fn a_lock_in_a_directory_that_does_not_exist_is_an_error() {
        let lock_path = fixture::lock_path_factory("wootswitch_absence");

        let keyboard_lock = KeyboardLock::try_from(&lock_path);

        assert!(matches!(keyboard_lock, Err(KeyboardError::Lock { .. })));
    }

    #[test]
    fn an_error_of_the_unlock_is_reported() {
        let error = io::Error::from(io::ErrorKind::InvalidInput);

        KeyboardLock::report_error(Err(error));

        KeyboardLock::report_error(Ok(()));
    }
}
