use crate::listing::ListingText;
use domain_driven_design_application::layer::{Layer, PresentationLayer};
use serde::Serialize;
use wootswitch_application::listing::ProfileListing;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize)]
pub(crate) struct WaybarModule {
    text: String,
    tooltip: String,
    #[serde(rename = "class")]
    style_class: String,
    #[serde(rename = "alt")]
    alternative_text: String,
}

impl Layer for WaybarModule {
    type Layer = PresentationLayer;
}

impl From<&ProfileListing> for WaybarModule {
    fn from(profile_listing: &ProfileListing) -> Self {
        let tooltip = ListingText::from(profile_listing).to_string();
        let (text, style_class) = match profile_listing.maybe_active_profile() {
            Some(profile) => (
                String::from(profile.name()),
                format!("profile-{}", profile.ordinal()),
            ),
            None => (String::new(), String::from("profile-unknown")),
        };
        let alternative_text = text.clone();
        Self {
            text,
            tooltip,
            style_class,
            alternative_text,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use wootswitch_application::listing::tests::fixture::listing_factory;

    #[test]
    fn a_module_shows_the_active_profile_and_every_profile_in_its_tooltip() {
        let profile_listing = listing_factory(Some(1));

        let waybar_module = WaybarModule::from(&profile_listing);

        let text = serde_json::to_string(&waybar_module).unwrap();
        let expectation = r#"{"text":"CS2","tooltip":"  Profile 1: Coding\n* Profile 2: CS2 (current)","class":"profile-2","alt":"CS2"}"#;
        assert_eq!(text, expectation);
    }

    #[test]
    fn a_module_without_an_active_profile_has_the_class_of_an_unknown_one() {
        let profile_listing = listing_factory(None);

        let waybar_module = WaybarModule::from(&profile_listing);

        assert_eq!(waybar_module.style_class, "profile-unknown");
        assert_eq!(waybar_module.text, "");
        assert_eq!(waybar_module.alternative_text, "");
    }
}
