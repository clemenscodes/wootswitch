use crate::Profile;
use crate::name::ProfileName;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use core::fmt;
use domain_driven_design_application::layer::{DomainLayer, Layer};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum SelectionError {
    OrdinalZero,
    OrdinalRange {
        ordinal: u8,
        profile_count: usize,
    },
    NameAbsence {
        profile_name: ProfileName,
    },
    NameAmbiguity {
        profile_name: ProfileName,
        candidates: Vec<Profile>,
    },
    ActiveProfileAbsence,
}

impl Layer for SelectionError {
    type Layer = DomainLayer;
}

impl fmt::Display for SelectionError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::OrdinalZero => write!(formatter, "Profile number must be 1 or higher"),
            Self::OrdinalRange {
                ordinal,
                profile_count,
            } => write!(
                formatter,
                "Profile {ordinal} does not exist (keyboard has {profile_count} profiles)"
            ),
            Self::NameAbsence { profile_name } => {
                write!(formatter, "No profile named '{profile_name}'")
            }
            Self::NameAmbiguity {
                profile_name,
                candidates,
            } => {
                let lines = candidates.iter().map(|profile| format!("\n  {profile}"));
                let candidates_text = String::from_iter(lines);
                write!(
                    formatter,
                    "Ambiguous name '{profile_name}', use a number instead:{candidates_text}"
                )
            }
            Self::ActiveProfileAbsence => {
                write!(formatter, "Could not read current profile from keyboard")
            }
        }
    }
}

impl core::error::Error for SelectionError {}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::slot::ProfileSlot;
    use alloc::string::ToString;

    #[test]
    fn every_error_of_a_selection_reads_as_what_is_wrong_with_it() {
        let profile_name = ProfileName::from(String::from("Coding"));
        let candidates = [0, 2]
            .map(|slot_index| Profile::from((ProfileSlot::from(slot_index), profile_name.clone())));
        let errors = [
            SelectionError::OrdinalZero,
            SelectionError::OrdinalRange {
                ordinal: 9,
                profile_count: 3,
            },
            SelectionError::NameAbsence {
                profile_name: profile_name.clone(),
            },
            SelectionError::NameAmbiguity {
                profile_name,
                candidates: Vec::from(candidates),
            },
            SelectionError::ActiveProfileAbsence,
        ];

        let texts = errors.map(|error| error.to_string());

        let expectation = [
            "Profile number must be 1 or higher",
            "Profile 9 does not exist (keyboard has 3 profiles)",
            "No profile named 'Coding'",
            "Ambiguous name 'Coding', use a number instead:\n  1: Coding\n  3: Coding",
            "Could not read current profile from keyboard",
        ];
        assert_eq!(texts, expectation);
    }
}
