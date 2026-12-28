pub mod error;
pub mod query;

use crate::profile::Profile;
use crate::profile::activity::ProfileActivity;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use wootswitch_core_profile::listing;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ProfileListing {
    profiles: Vec<Profile>,
}

impl Layer for ProfileListing {
    type Layer = ApplicationLayer;
}

impl ProfileListing {
    pub fn profiles(&self) -> &[Profile] {
        &self.profiles
    }

    pub fn maybe_active_profile(&self) -> Option<&Profile> {
        self.profiles
            .iter()
            .find(|profile| profile.profile_activity() == ProfileActivity::Activity)
    }
}

impl From<&listing::ProfileListing> for ProfileListing {
    fn from(profile_listing: &listing::ProfileListing) -> Self {
        let maybe_active_slot = profile_listing.maybe_active_slot();
        let profiles = profile_listing
            .profiles()
            .iter()
            .map(|profile| {
                let profile_activity = if maybe_active_slot == Some(profile.profile_slot()) {
                    ProfileActivity::Activity
                } else {
                    ProfileActivity::Inactivity
                };
                Profile::from((profile, profile_activity))
            })
            .collect();
        Self { profiles }
    }
}

#[cfg(any(test, feature = "fixture"))]
pub mod tests {

    pub mod fixture {
        use crate::listing::ProfileListing;
        use wootswitch_core_profile::Profile;
        use wootswitch_core_profile::listing;
        use wootswitch_core_profile::name::ProfileName;
        use wootswitch_core_profile::slot::ProfileSlot;

        pub fn listing_factory(maybe_active_slot: Option<u8>) -> ProfileListing {
            let profiles = [(0, "Coding"), (1, "CS2")].map(|(slot_index, name)| {
                let profile_slot = ProfileSlot::from(slot_index);
                let profile_name = ProfileName::from(String::from(name));
                Profile::from((profile_slot, profile_name))
            });
            let maybe_active_slot = maybe_active_slot.map(ProfileSlot::from);
            let profile_listing = listing::ProfileListing::try_from((
                Vec::from(profiles),
                maybe_active_slot,
            ))
            .unwrap();
            ProfileListing::from(&profile_listing)
        }
    }

    #[test]
    fn a_listing_marks_only_the_profile_in_the_active_slot() {
        let slot_index = Some(1);

        let profile_listing = fixture::listing_factory(slot_index);

        let profiles = profile_listing.profiles();
        assert_eq!(profiles.len(), 2);
        assert_eq!(profile_listing.maybe_active_profile(), Some(&profiles[1]));
    }

    #[test]
    fn a_listing_without_an_active_slot_has_no_active_profile() {
        let slot_index = None;

        let profile_listing = fixture::listing_factory(slot_index);

        assert_eq!(profile_listing.maybe_active_profile(), None);
    }
}
