use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use std::fmt;
use wootswitch_core_profile::listing::error;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct ListingError {
    error: error::ListingError,
}

impl Layer for ListingError {
    type Layer = ApplicationLayer;
}

impl From<error::ListingError> for ListingError {
    fn from(error: error::ListingError) -> Self {
        Self { error }
    }
}

impl fmt::Display for ListingError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}", self.error)
    }
}

impl core::error::Error for ListingError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_error_of_a_listing_reads_as_the_one_of_the_core() {
        let core_error = error::ListingError::ProfileAbsence;

        let error = ListingError::from(core_error);

        assert_eq!(error.to_string(), core_error.to_string());
    }
}
