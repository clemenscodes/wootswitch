use crate::lock::path::LockPath;
use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use hidapi::HidError;
use std::{fmt, io};

#[derive(Debug)]
pub enum KeyboardError {
    Lock {
        lock_path: LockPath,
        error: io::Error,
    },
    Initialization {
        error: HidError,
    },
    KeyboardAbsence,
    Access {
        model: String,
        error: HidError,
    },
    Transfer {
        error: HidError,
    },
}

impl Layer for KeyboardError {
    type Layer = InfrastructureLayer;
}

impl From<HidError> for KeyboardError {
    fn from(error: HidError) -> Self {
        Self::Transfer { error }
    }
}

impl KeyboardError {
    pub(crate) fn try_convert_initialization<ValueType>(
        initialization: Result<ValueType, HidError>,
    ) -> Result<ValueType, Self> {
        initialization.map_err(|error| Self::Initialization { error })
    }

    pub(crate) fn try_convert_access<ValueType>(
        access: Result<ValueType, HidError>,
        model: &str,
    ) -> Result<ValueType, Self> {
        access.map_err(|error| Self::Access {
            model: String::from(model),
            error,
        })
    }
}

impl fmt::Display for KeyboardError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Lock { lock_path, error } => {
                let path = lock_path.path().display();
                write!(formatter, "Failed to lock {path}: {error}")
            }
            Self::Initialization { error } => {
                write!(formatter, "Failed to initialize HID API: {error}")
            }
            Self::KeyboardAbsence => write!(
                formatter,
                "No Wooting keyboard found. Make sure it is connected and Wootility is not open."
            ),
            Self::Access { model, error } => write!(
                formatter,
                "Failed to open {model}. Check that the udev rules are installed (programs.wootswitch.enable = true): {error}"
            ),
            Self::Transfer { error } => write!(formatter, "HID transfer failed: {error}"),
        }
    }
}

impl core::error::Error for KeyboardError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_error_of_the_keyboard_reads_as_what_failed() {
        let lock_path = LockPath::from(Some("/run".into()));
        let initialization: Result<(), KeyboardError> = KeyboardError::try_convert_initialization(
            Err(HidError::InitializationError),
        );
        let access: Result<(), KeyboardError> = KeyboardError::try_convert_access(
            Err(HidError::InvalidZeroSizeData),
            "60HE",
        );
        let errors = [
            KeyboardError::Lock {
                lock_path,
                error: io::Error::from(io::ErrorKind::PermissionDenied),
            },
            initialization.unwrap_err(),
            KeyboardError::KeyboardAbsence,
            access.unwrap_err(),
            KeyboardError::from(HidError::InvalidZeroSizeData),
        ];

        let texts = errors.map(|error| error.to_string());

        let expectation = [
            "Failed to lock /run/wootswitch.lock: permission denied",
            "Failed to initialize HID API: Failed to initialize hidapi",
            "No Wooting keyboard found. Make sure it is connected and Wootility is not open.",
            "Failed to open 60HE. Check that the udev rules are installed (programs.wootswitch.enable = true): Invalid data: size can not be 0",
            "HID transfer failed: Invalid data: size can not be 0",
        ];
        assert_eq!(texts, expectation);
    }
}
