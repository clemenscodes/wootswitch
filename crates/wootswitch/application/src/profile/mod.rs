pub mod activity;
pub mod switch;

use crate::profile::activity::ProfileActivity;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Profile {
    ordinal: u16,
    name: String,
    profile_activity: ProfileActivity,
}

impl Layer for Profile {
    type Layer = ApplicationLayer;
}

impl Profile {
    pub fn ordinal(&self) -> u16 {
        self.ordinal
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn profile_activity(&self) -> ProfileActivity {
        self.profile_activity
    }
}

impl From<(&wootswitch_core_profile::Profile, ProfileActivity)> for Profile {
    fn from(
        (profile, profile_activity): (&wootswitch_core_profile::Profile, ProfileActivity),
    ) -> Self {
        let ordinal = profile.profile_slot().ordinal();
        let name = String::from(profile.profile_name().text());
        Self {
            ordinal,
            name,
            profile_activity,
        }
    }
}

impl fmt::Display for Profile {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "Profile {}: {}", self.ordinal, self.name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use wootswitch_core_profile::name::ProfileName;
    use wootswitch_core_profile::slot::ProfileSlot;

    #[test]
    fn a_profile_reads_as_its_ordinal_and_its_name() {
        let profile_name = ProfileName::from(String::from("CS2"));
        let core_profile = wootswitch_core_profile::Profile::from((
            ProfileSlot::from(1),
            profile_name,
        ));

        let profile = Profile::from((&core_profile, ProfileActivity::Inactivity));

        assert_eq!(profile.ordinal(), 2);
        assert_eq!(profile.name(), "CS2");
        assert_eq!(profile.profile_activity(), ProfileActivity::Inactivity);
        assert_eq!(profile.to_string(), "Profile 2: CS2");
    }
}
