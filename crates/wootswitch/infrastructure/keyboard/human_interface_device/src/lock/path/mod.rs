use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use std::env::temp_dir;
use std::ffi::OsString;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct LockPath {
    path: PathBuf,
}

impl Layer for LockPath {
    type Layer = InfrastructureLayer;
}

impl From<Option<OsString>> for LockPath {
    fn from(maybe_runtime_directory: Option<OsString>) -> Self {
        let directory = maybe_runtime_directory.map_or_else(temp_dir, PathBuf::from);
        let path = directory.join(Self::FILE_NAME);
        Self { path }
    }
}

impl LockPath {
    const FILE_NAME: &str = "wootswitch.lock";

    pub fn path(&self) -> &Path {
        &self.path
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_lock_is_in_the_runtime_directory_or_else_in_the_temporary_one() {
        let maybe_runtime_directories = [Some(OsString::from("/run/user/1000")), None];

        let lock_paths = maybe_runtime_directories.map(LockPath::from);

        assert_eq!(
            lock_paths[0].path(),
            Path::new("/run/user/1000/wootswitch.lock")
        );
        assert_eq!(lock_paths[1].path(), temp_dir().join("wootswitch.lock"));
    }
}
