#![no_std]

extern crate alloc;

pub mod listing;
pub mod name;
pub mod selection;
pub mod slot;

use core::fmt;
use domain_driven_design_application::entity::Entity;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use name::ProfileName;
use slot::ProfileSlot;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Profile {
    profile_slot: ProfileSlot,
    profile_name: ProfileName,
}

impl Layer for Profile {
    type Layer = DomainLayer;
}

impl Entity for Profile {
    type Identity = ProfileSlot;

    fn identity(&self) -> &Self::Identity {
        &self.profile_slot
    }
}

impl Profile {
    pub fn profile_slot(&self) -> ProfileSlot {
        self.profile_slot
    }

    pub fn profile_name(&self) -> &ProfileName {
        &self.profile_name
    }
}

impl From<(ProfileSlot, ProfileName)> for Profile {
    fn from((profile_slot, profile_name): (ProfileSlot, ProfileName)) -> Self {
        Self {
            profile_slot,
            profile_name,
        }
    }
}

impl fmt::Display for Profile {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}: {}", self.profile_slot, self.profile_name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::string::{String, ToString};

    #[test]
    fn a_profile_is_identified_by_its_slot_and_reads_as_its_ordinal_and_name() {
        let profile_slot = ProfileSlot::from(1);
        let profile_name = ProfileName::from(String::from("CS2"));

        let profile = Profile::from((profile_slot, profile_name.clone()));

        assert_eq!(profile.identity(), &profile_slot);
        assert_eq!(profile.profile_slot(), profile_slot);
        assert_eq!(profile.profile_name(), &profile_name);
        assert_eq!(profile.to_string(), "2: CS2");
    }
}
