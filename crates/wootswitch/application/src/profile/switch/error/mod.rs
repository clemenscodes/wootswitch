use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use std::fmt;
use wootswitch_core_profile::selection::error;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct SwitchError {
    error: error::SelectionError,
}

impl Layer for SwitchError {
    type Layer = ApplicationLayer;
}

impl From<error::SelectionError> for SwitchError {
    fn from(error: error::SelectionError) -> Self {
        Self { error }
    }
}

impl fmt::Display for SwitchError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}", self.error)
    }
}

impl core::error::Error for SwitchError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_error_of_a_switch_reads_as_the_selection_that_failed() {
        let core_error = error::SelectionError::OrdinalZero;

        let error = SwitchError::from(core_error.clone());

        assert_eq!(error.to_string(), core_error.to_string());
    }
}
