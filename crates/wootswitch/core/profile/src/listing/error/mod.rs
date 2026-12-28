use core::fmt;
use domain_driven_design_application::layer::{DomainLayer, Layer};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub enum ListingError {
    ProfileAbsence,
}

impl Layer for ListingError {
    type Layer = DomainLayer;
}

impl fmt::Display for ListingError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ProfileAbsence => write!(formatter, "No profiles found on keyboard"),
        }
    }
}

impl core::error::Error for ListingError {}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::string::ToString;

    #[test]
    fn the_absence_of_every_profile_reads_as_that_error() {
        let error = ListingError::ProfileAbsence;

        let text = error.to_string();

        assert_eq!(text, "No profiles found on keyboard");
    }
}
