pub mod error;

use crate::Profile;
use crate::listing::error::ListingError;
use crate::name::ProfileName;
use crate::selection::ProfileSelection;
use crate::selection::error::SelectionError;
use crate::slot::ProfileSlot;
use alloc::vec::Vec;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ProfileListing {
    profiles: Vec<Profile>,
    maybe_active_slot: Option<ProfileSlot>,
}

impl Layer for ProfileListing {
    type Layer = DomainLayer;
}

impl ValueObject for ProfileListing {}

impl TryFrom<(Vec<Profile>, Option<ProfileSlot>)> for ProfileListing {
    type Error = ListingError;

    fn try_from(
        (profiles, maybe_active_slot): (Vec<Profile>, Option<ProfileSlot>),
    ) -> Result<Self, Self::Error> {
        if profiles.is_empty() {
            return Err(ListingError::ProfileAbsence);
        }
        let profile_listing = Self {
            profiles,
            maybe_active_slot,
        };
        Ok(profile_listing)
    }
}

impl ProfileListing {
    pub fn profiles(&self) -> &[Profile] {
        &self.profiles
    }

    pub fn maybe_active_slot(&self) -> Option<ProfileSlot> {
        self.maybe_active_slot
    }

    pub fn try_select_profile(
        &self,
        profile_selection: &ProfileSelection,
    ) -> Result<&Profile, SelectionError> {
        match profile_selection {
            ProfileSelection::Ordinal { ordinal } => self.try_select_ordinal(*ordinal),
            ProfileSelection::Name { profile_name } => self.try_select_name(profile_name),
            ProfileSelection::Successor => self.try_select_neighbor(1),
            ProfileSelection::Predecessor => {
                let predecessor_distance = self.profiles.len() - 1;
                self.try_select_neighbor(predecessor_distance)
            }
        }
    }

    fn try_select_ordinal(&self, ordinal: u8) -> Result<&Profile, SelectionError> {
        let slot_index = ordinal.checked_sub(1).ok_or(SelectionError::OrdinalZero)?;
        let profile_count = self.profiles.len();
        self.profiles
            .get(usize::from(slot_index))
            .ok_or(SelectionError::OrdinalRange {
                ordinal,
                profile_count,
            })
    }

    fn try_select_name(&self, profile_name: &ProfileName) -> Result<&Profile, SelectionError> {
        let text = profile_name.text();
        let candidates = Vec::from_iter(
            self.profiles
                .iter()
                .filter(|profile| profile.profile_name().text().eq_ignore_ascii_case(text)),
        );
        let profile_name = profile_name.clone();
        match candidates.as_slice() {
            [] => Err(SelectionError::NameAbsence { profile_name }),
            [profile] => Ok(*profile),
            [..] => Err(SelectionError::NameAmbiguity {
                profile_name,
                candidates: candidates.into_iter().cloned().collect(),
            }),
        }
    }

    fn try_select_neighbor(&self, distance: usize) -> Result<&Profile, SelectionError> {
        let active_slot = self
            .maybe_active_slot
            .ok_or(SelectionError::ActiveProfileAbsence)?;
        let slot_index = usize::from(active_slot.slot_index());
        let neighbor = (slot_index + distance) % self.profiles.len();
        Ok(&self.profiles[neighbor])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::string::String;
    use alloc::vec;

    mod fixture {
        use super::*;

        pub(super) fn listing_factory(
            names: &[&str],
            maybe_active_slot: Option<u8>,
        ) -> ProfileListing {
            let profiles: Vec<Profile> = (0..)
                .map(ProfileSlot::from)
                .zip(
                    names
                        .iter()
                        .copied()
                        .map(String::from)
                        .map(ProfileName::from),
                )
                .map(Profile::from)
                .collect();
            let maybe_active_slot = maybe_active_slot.map(ProfileSlot::from);
            ProfileListing::try_from((profiles, maybe_active_slot)).unwrap()
        }
    }

    #[test]
    fn a_listing_contains_its_profiles_and_its_active_slot() {
        let profile_listing = fixture::listing_factory(&["Coding", "CS2"], Some(1));

        let profiles = profile_listing.profiles();

        assert_eq!(profiles.len(), 2);
        assert_eq!(
            profile_listing.maybe_active_slot(),
            Some(ProfileSlot::from(1))
        );
    }

    #[test]
    fn a_listing_without_a_profile_is_an_error() {
        let profiles = Vec::new();

        let profile_listing = ProfileListing::try_from((profiles, None));

        assert_eq!(profile_listing, Err(ListingError::ProfileAbsence));
    }

    #[test]
    fn an_ordinal_selects_the_profile_in_its_slot() {
        let profile_listing = fixture::listing_factory(&["Coding", "CS2"], Some(0));
        let profile_selection = ProfileSelection::Ordinal { ordinal: 2 };

        let profile = profile_listing.try_select_profile(&profile_selection);

        assert_eq!(profile, Ok(&profile_listing.profiles()[1]));
    }

    #[test]
    fn the_first_and_the_last_ordinal_select_the_first_and_the_last_profile() {
        let profile_listing = fixture::listing_factory(&["Coding"; 8], Some(0));

        let slots = [1, 8].map(|ordinal| {
            profile_listing
                .try_select_profile(&ProfileSelection::Ordinal { ordinal })
                .map(Profile::profile_slot)
        });

        assert_eq!(slots, [0, 7].map(ProfileSlot::from).map(Ok));
    }

    #[test]
    fn an_ordinal_of_zero_or_beyond_the_profiles_is_an_error() {
        let profile_listing = fixture::listing_factory(&["Coding", "CS2"], Some(0));

        let selection_errors = [0, 3].map(|ordinal| {
            profile_listing.try_select_profile(&ProfileSelection::Ordinal { ordinal })
        });

        let expectation = [
            Err(SelectionError::OrdinalZero),
            Err(SelectionError::OrdinalRange {
                ordinal: 3,
                profile_count: 2,
            }),
        ];
        assert_eq!(selection_errors, expectation);
    }

    #[test]
    fn a_name_selects_its_profile_in_any_case() {
        let profile_listing = fixture::listing_factory(&["Coding", "CS2"], None);
        let profile_selection = ProfileSelection::from(String::from("cs2"));

        let profile = profile_listing.try_select_profile(&profile_selection);

        assert_eq!(profile, Ok(&profile_listing.profiles()[1]));
    }

    #[test]
    fn a_name_of_no_profile_is_an_error() {
        let profile_listing = fixture::listing_factory(&["Coding"], Some(0));
        let profile_selection = ProfileSelection::from(String::from("CS2"));

        let profile = profile_listing.try_select_profile(&profile_selection);

        let profile_name = ProfileName::from(String::from("CS2"));
        assert_eq!(profile, Err(SelectionError::NameAbsence { profile_name }));
    }

    #[test]
    fn a_name_of_two_profiles_is_an_error_that_names_both() {
        let profile_listing = fixture::listing_factory(&["Coding", "CS2", "coding"], Some(0));
        let profile_selection = ProfileSelection::from(String::from("coding"));

        let profile = profile_listing.try_select_profile(&profile_selection);

        let candidates = vec![
            profile_listing.profiles()[0].clone(),
            profile_listing.profiles()[2].clone(),
        ];
        let profile_name = ProfileName::from(String::from("coding"));
        let expectation = Err(SelectionError::NameAmbiguity {
            profile_name,
            candidates,
        });
        assert_eq!(profile, expectation);
    }

    #[test]
    fn the_successor_follows_the_active_profile_and_wraps_around() {
        let names = ["Coding", "CS2", "WC3"];

        let successors = [0, 1, 2].map(|slot_index| {
            let profile_listing = fixture::listing_factory(&names, Some(slot_index));
            profile_listing
                .try_select_profile(&ProfileSelection::Successor)
                .cloned()
                .map(|profile| profile.profile_slot().slot_index())
        });

        assert_eq!(successors, [Ok(1), Ok(2), Ok(0)]);
    }

    #[test]
    fn the_predecessor_precedes_the_active_profile_and_wraps_around() {
        let names = ["Coding", "CS2", "WC3"];

        let predecessors = [0, 1, 2].map(|slot_index| {
            let profile_listing = fixture::listing_factory(&names, Some(slot_index));
            profile_listing
                .try_select_profile(&ProfileSelection::Predecessor)
                .cloned()
                .map(|profile| profile.profile_slot().slot_index())
        });

        assert_eq!(predecessors, [Ok(2), Ok(0), Ok(1)]);
    }

    #[test]
    fn a_neighbor_of_an_unknown_active_profile_is_an_error() {
        let profile_listing = fixture::listing_factory(&["Coding"], None);

        let profile = profile_listing.try_select_profile(&ProfileSelection::Successor);

        assert_eq!(profile, Err(SelectionError::ActiveProfileAbsence));
    }
}
