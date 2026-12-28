pub mod error;

use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use wootswitch_core_profile::selection::ProfileSelection;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ProfileSwitch {
    Profile { text: String },
    Successor,
    Predecessor,
}

impl Layer for ProfileSwitch {
    type Layer = ApplicationLayer;
}

impl From<ProfileSwitch> for ProfileSelection {
    fn from(profile_switch: ProfileSwitch) -> Self {
        match profile_switch {
            ProfileSwitch::Profile { text } => Self::from(text),
            ProfileSwitch::Successor => Self::Successor,
            ProfileSwitch::Predecessor => Self::Predecessor,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_switch_selects_its_profile() {
        let text = String::from("2");
        let profile_switches = [
            ProfileSwitch::Profile { text },
            ProfileSwitch::Successor,
            ProfileSwitch::Predecessor,
        ];

        let profile_selections = profile_switches.map(ProfileSelection::from);

        let expectation = [
            ProfileSelection::Ordinal { ordinal: 2 },
            ProfileSelection::Successor,
            ProfileSelection::Predecessor,
        ];
        assert_eq!(profile_selections, expectation);
    }
}
