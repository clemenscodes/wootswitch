pub mod error;

use crate::name::ProfileName;
use alloc::string::String;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ProfileSelection {
    Ordinal { ordinal: u8 },
    Name { profile_name: ProfileName },
    Successor,
    Predecessor,
}

impl Layer for ProfileSelection {
    type Layer = DomainLayer;
}

impl ValueObject for ProfileSelection {}

impl From<String> for ProfileSelection {
    fn from(text: String) -> Self {
        match text.parse() {
            Ok(ordinal) => Self::Ordinal { ordinal },
            Err(_) => Self::Name {
                profile_name: ProfileName::from(text),
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_text_of_digits_selects_an_ordinal() {
        let text = String::from("2");

        let profile_selection = ProfileSelection::from(text);

        assert_eq!(profile_selection, ProfileSelection::Ordinal { ordinal: 2 });
    }

    #[test]
    fn every_other_text_selects_a_name() {
        let texts = ["CS2", "300"].map(String::from);

        let profile_selections = texts.clone().map(ProfileSelection::from);

        let expectation = texts.map(|text| ProfileSelection::Name {
            profile_name: ProfileName::from(text),
        });
        assert_eq!(profile_selections, expectation);
    }
}
