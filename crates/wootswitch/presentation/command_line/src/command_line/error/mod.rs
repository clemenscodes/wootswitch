use domain_driven_design_application::layer::{Layer, PresentationLayer};
use std::fmt;
use wootswitch_application::SwitcherError;

#[derive(Debug)]
pub(crate) enum CommandLineError<KeyboardErrorType> {
    Switcher {
        error: SwitcherError<KeyboardErrorType>,
    },
    Waybar {
        error: serde_json::Error,
    },
    ActiveProfileAbsence,
}

impl<KeyboardErrorType> Layer for CommandLineError<KeyboardErrorType> {
    type Layer = PresentationLayer;
}

impl<KeyboardErrorType> From<SwitcherError<KeyboardErrorType>>
    for CommandLineError<KeyboardErrorType>
{
    fn from(error: SwitcherError<KeyboardErrorType>) -> Self {
        Self::Switcher { error }
    }
}

impl<KeyboardErrorType> From<serde_json::Error> for CommandLineError<KeyboardErrorType> {
    fn from(error: serde_json::Error) -> Self {
        Self::Waybar { error }
    }
}

impl<KeyboardErrorType: fmt::Display> fmt::Display for CommandLineError<KeyboardErrorType> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Switcher { error } => write!(formatter, "{error}"),
            Self::Waybar { error } => write!(formatter, "{error}"),
            Self::ActiveProfileAbsence => {
                write!(formatter, "Could not read current profile from keyboard")
            }
        }
    }
}

impl<KeyboardErrorType: fmt::Debug + fmt::Display> core::error::Error
    for CommandLineError<KeyboardErrorType>
{
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_error_of_the_command_line_reads_as_its_cause() {
        let waybar_error = serde_json::from_str::<bool>("").unwrap_err();
        let errors = [
            CommandLineError::from(SwitcherError::from("the keyboard is broken")),
            CommandLineError::from(waybar_error),
            CommandLineError::ActiveProfileAbsence,
        ];

        let texts = errors.map(|error| error.to_string());

        let expectation = [
            "the keyboard is broken",
            "EOF while parsing a value at line 1 column 0",
            "Could not read current profile from keyboard",
        ];
        assert_eq!(texts, expectation);
    }
}
