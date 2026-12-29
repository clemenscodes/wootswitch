use domain_driven_design_application::layer::{Layer, PresentationLayer};
use std::fmt;
use wootswitch_application::listing::ProfileListing;
use wootswitch_application::profile::Profile;
use wootswitch_application::profile::activity::ProfileActivity;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(crate) struct ListingText {
    text: String,
}

impl Layer for ListingText {
    type Layer = PresentationLayer;
}

impl From<&ProfileListing> for ListingText {
    fn from(profile_listing: &ProfileListing) -> Self {
        let lines = Vec::from_iter(profile_listing.profiles().iter().map(Self::format_line));
        let text = lines.join("\n");
        Self { text }
    }
}

impl ListingText {
    fn format_line(profile: &Profile) -> String {
        match profile.profile_activity() {
            ProfileActivity::Activity => format!("* {profile} (current)"),
            ProfileActivity::Inactivity => format!("  {profile}"),
        }
    }
}

impl fmt::Display for ListingText {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}", self.text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use wootswitch_application::listing::tests::fixture::listing_factory;

    #[test]
    fn a_listing_reads_as_a_line_for_every_profile_and_marks_the_active_one() {
        let profile_listing = listing_factory(Some(1));

        let listing_text = ListingText::from(&profile_listing);

        let expectation = "  Profile 1: Coding\n* Profile 2: CS2 (current)";
        assert_eq!(listing_text.to_string(), expectation);
    }

    #[test]
    fn a_listing_without_an_active_profile_marks_no_line() {
        let profile_listing = listing_factory(None);

        let listing_text = ListingText::from(&profile_listing);

        let expectation = "  Profile 1: Coding\n  Profile 2: CS2";
        assert_eq!(listing_text.to_string(), expectation);
    }
}
