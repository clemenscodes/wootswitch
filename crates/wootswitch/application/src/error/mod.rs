use crate::listing::error::ListingError;
use crate::profile::switch::error::SwitchError;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use std::fmt;
use std::time::Duration;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum SwitcherError<KeyboardErrorType> {
    Keyboard { error: KeyboardErrorType },
    Listing { error: ListingError },
    Switch { error: SwitchError },
    ResponseAbsence { response_count: usize },
    ActivationAbsence { ordinal: u16, time_limit: Duration },
}

impl<KeyboardErrorType> Layer for SwitcherError<KeyboardErrorType> {
    type Layer = ApplicationLayer;
}

impl<KeyboardErrorType> From<KeyboardErrorType> for SwitcherError<KeyboardErrorType> {
    fn from(error: KeyboardErrorType) -> Self {
        Self::Keyboard { error }
    }
}

impl<KeyboardErrorType: fmt::Display> fmt::Display for SwitcherError<KeyboardErrorType> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Keyboard { error } => write!(formatter, "{error}"),
            Self::Listing { error } => write!(formatter, "{error}"),
            Self::Switch { error } => write!(formatter, "{error}"),
            Self::ResponseAbsence { response_count } => write!(
                formatter,
                "keyboard not responding: no matching response after {response_count} reads"
            ),
            Self::ActivationAbsence {
                ordinal,
                time_limit,
            } => write!(
                formatter,
                "keyboard did not report profile {ordinal} as active within {} ms",
                time_limit.as_millis()
            ),
        }
    }
}

impl<KeyboardErrorType: fmt::Debug + fmt::Display> core::error::Error
    for SwitcherError<KeyboardErrorType>
{
}

#[cfg(test)]
mod tests {
    use super::*;
    use wootswitch_core_profile::listing;
    use wootswitch_core_profile::selection::error::SelectionError;

    #[test]
    fn every_error_of_the_switcher_reads_as_its_cause() {
        let errors = [
            SwitcherError::from("the keyboard is broken"),
            SwitcherError::Listing {
                error: ListingError::from(listing::error::ListingError::ProfileAbsence),
            },
            SwitcherError::Switch {
                error: SwitchError::from(SelectionError::OrdinalZero),
            },
            SwitcherError::ResponseAbsence { response_count: 8 },
            SwitcherError::ActivationAbsence {
                ordinal: 2,
                time_limit: Duration::from_secs(3),
            },
        ];

        let texts = errors.map(|error| error.to_string());

        let expectation = [
            "the keyboard is broken",
            "No profiles found on keyboard",
            "Profile number must be 1 or higher",
            "keyboard not responding: no matching response after 8 reads",
            "keyboard did not report profile 2 as active within 3000 ms",
        ];
        assert_eq!(texts, expectation);
    }
}
