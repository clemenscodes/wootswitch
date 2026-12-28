mod session;

use crate::clock::Clock;
use crate::error::SwitcherError;
use crate::keyboard::Keyboard;
use crate::listing::ProfileListing;
use crate::listing::query::ListingQuery;
use crate::profile::Profile;
use crate::profile::activity::ProfileActivity;
use crate::profile::switch::ProfileSwitch;
use crate::profile::switch::error::SwitchError;
use crate::switcher::session::Session;
use domain_driven_design_application::application_service::ApplicationService;
use domain_driven_design_application::command::SynchronousCommandHandler;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::query::SynchronousQueryHandler;
use wootswitch_core_profile::selection::ProfileSelection;

type KeyboardSwitcherError<KeyboardType> = SwitcherError<<KeyboardType as Keyboard>::KeyboardError>;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ProfileSwitcher<KeyboardType, ClockType> {
    keyboard: KeyboardType,
    clock: ClockType,
}

impl<KeyboardType, ClockType> Layer for ProfileSwitcher<KeyboardType, ClockType> {
    type Layer = ApplicationLayer;
}

impl<KeyboardType, ClockType> ApplicationService for ProfileSwitcher<KeyboardType, ClockType> {}

impl<KeyboardType, ClockType> From<(KeyboardType, ClockType)>
    for ProfileSwitcher<KeyboardType, ClockType>
{
    fn from((keyboard, clock): (KeyboardType, ClockType)) -> Self {
        Self { keyboard, clock }
    }
}

impl<KeyboardType: Keyboard, ClockType: Clock> ProfileSwitcher<KeyboardType, ClockType> {
    fn try_open_session(
        &self,
    ) -> Result<Session<'_, KeyboardType::Connection, ClockType>, KeyboardSwitcherError<KeyboardType>>
    {
        let connection = self.keyboard.try_open_connection()?;
        Ok(Session::from((connection, &self.clock)))
    }

    fn try_activate_selection(
        &self,
        profile_switch: ProfileSwitch,
    ) -> Result<Profile, KeyboardSwitcherError<KeyboardType>> {
        let session = self.try_open_session()?;
        let profile_listing = session.try_read_listing()?;
        let profile_selection = ProfileSelection::from(profile_switch);
        let profile = profile_listing
            .try_select_profile(&profile_selection)
            .map_err(|error| SwitcherError::Switch {
                error: SwitchError::from(error),
            })?;
        let profile_slot = profile.profile_slot();
        if profile_listing.maybe_active_slot() != Some(profile_slot) {
            session.try_activate_slot(profile_slot)?;
        }
        Ok(Profile::from((profile, ProfileActivity::Activity)))
    }
}

impl<KeyboardType: Keyboard, ClockType: Clock>
    SynchronousQueryHandler<ListingQuery<KeyboardSwitcherError<KeyboardType>>>
    for ProfileSwitcher<KeyboardType, ClockType>
{
    fn resolve_query(
        &self,
        _: ListingQuery<KeyboardSwitcherError<KeyboardType>>,
    ) -> Result<ProfileListing, KeyboardSwitcherError<KeyboardType>> {
        let session = self.try_open_session()?;
        let profile_listing = session.try_read_listing()?;
        Ok(ProfileListing::from(&profile_listing))
    }
}

impl<KeyboardType: Keyboard, ClockType: Clock> SynchronousCommandHandler<ProfileSwitch>
    for ProfileSwitcher<KeyboardType, ClockType>
{
    type Outcome = Result<Profile, KeyboardSwitcherError<KeyboardType>>;

    fn dispatch_command(&self, profile_switch: ProfileSwitch) -> Self::Outcome {
        self.try_activate_selection(profile_switch)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::clock::tests::fixture::FixtureClock;
    use crate::keyboard::firmware::Firmware;
    use crate::keyboard::tests::fixture::{FixtureError, FixtureKeyboard, keyboard_factory};
    use wootswitch_core_profile::selection::error::SelectionError;

    mod fixture {
        use super::*;

        pub(super) fn switcher_factory(
            keyboard: &FixtureKeyboard,
        ) -> ProfileSwitcher<FixtureKeyboard, FixtureClock> {
            ProfileSwitcher::from((keyboard.clone(), FixtureClock::default()))
        }
    }

    #[test]
    fn the_listing_query_yields_the_profiles_and_the_active_one() {
        let keyboard = keyboard_factory(Firmware::Arm);
        let profile_switcher = fixture::switcher_factory(&keyboard);

        let profile_listing = profile_switcher
            .resolve_query(ListingQuery::from(()))
            .unwrap();

        assert_eq!(profile_listing.profiles().len(), 3);
        assert_eq!(
            profile_listing.maybe_active_profile().unwrap().name(),
            "Coding"
        );
    }

    #[test]
    fn a_switch_activates_its_profile_and_yields_it() {
        let keyboard = keyboard_factory(Firmware::Arm);
        let profile_switcher = fixture::switcher_factory(&keyboard);
        let text = String::from("cs2");

        let profile = profile_switcher.dispatch_command(ProfileSwitch::Profile { text });

        assert_eq!(profile.unwrap().to_string(), "Profile 2: CS2");
        assert_eq!(*keyboard.active_slot.lock().unwrap(), 1);
    }

    #[test]
    fn a_switch_to_the_active_profile_leaves_the_keyboard_alone() {
        let keyboard = keyboard_factory(Firmware::Arm);
        let profile_switcher = fixture::switcher_factory(&keyboard);
        let text = String::from("1");

        let profile = profile_switcher.dispatch_command(ProfileSwitch::Profile { text });

        assert_eq!(profile.unwrap().to_string(), "Profile 1: Coding");
        assert!(!keyboard.instruction_codes().contains(&23));
    }

    #[test]
    fn a_switch_to_the_predecessor_and_back_ends_where_it_started() {
        let keyboard = keyboard_factory(Firmware::Standard);
        let profile_switcher = fixture::switcher_factory(&keyboard);

        let ordinals = [ProfileSwitch::Predecessor, ProfileSwitch::Successor].map(
            |profile_switch| {
                let profile = profile_switcher.dispatch_command(profile_switch);
                profile.unwrap().ordinal()
            },
        );

        assert_eq!(ordinals, [3, 1]);
    }

    #[test]
    fn a_switch_to_a_profile_that_does_not_exist_is_an_error() {
        let keyboard = keyboard_factory(Firmware::Arm);
        let profile_switcher = fixture::switcher_factory(&keyboard);
        let text = String::from("4");

        let profile = profile_switcher.dispatch_command(ProfileSwitch::Profile { text });

        let error = SwitchError::from(SelectionError::OrdinalRange {
            ordinal: 4,
            profile_count: 3,
        });
        assert_eq!(profile, Err(SwitcherError::Switch { error }));
    }

    #[test]
    fn an_error_of_the_keyboard_ends_every_step_of_a_switch() {
        let errors = [
            FixtureError::Connection,
            FixtureError::Packet {
                instruction_code: 11,
            },
            FixtureError::Packet {
                instruction_code: 23,
            },
        ];

        let outcomes = errors.map(|error| {
            let mut keyboard = keyboard_factory(Firmware::Arm);
            keyboard.keyboard_errors = vec![error];
            let profile_switcher = fixture::switcher_factory(&keyboard);
            profile_switcher.dispatch_command(ProfileSwitch::Successor)
        });

        assert_eq!(
            outcomes,
            errors.map(|error| Err(SwitcherError::from(error)))
        );
    }

    #[test]
    fn an_error_of_the_keyboard_ends_the_listing_query() {
        let errors = [
            FixtureError::Connection,
            FixtureError::Packet {
                instruction_code: 11,
            },
        ];

        let outcomes = errors.map(|error| {
            let mut keyboard = keyboard_factory(Firmware::Arm);
            keyboard.keyboard_errors = vec![error];
            let profile_switcher = fixture::switcher_factory(&keyboard);
            profile_switcher.resolve_query(ListingQuery::from(()))
        });

        assert_eq!(
            outcomes,
            errors.map(|error| Err(SwitcherError::from(error)))
        );
    }
}
