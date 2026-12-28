use crate::clock::Clock;
use crate::error::SwitcherError;
use crate::keyboard;
use crate::keyboard::connection::Connection;
use crate::listing::error::ListingError;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use std::time::Duration;
use wootswitch_core_firmware::Firmware;
use wootswitch_core_firmware::instruction::Instruction;
use wootswitch_core_firmware::occupancy::SlotOccupancy;
use wootswitch_core_firmware::packet::Packet;
use wootswitch_core_firmware::response::Response;
use wootswitch_core_profile::Profile;
use wootswitch_core_profile::listing::ProfileListing;
use wootswitch_core_profile::name::ProfileName;
use wootswitch_core_profile::slot::ProfileSlot;

type SessionError<ConnectionType> = SwitcherError<<ConnectionType as Connection>::KeyboardError>;

pub(super) struct Session<'clock, ConnectionType, ClockType> {
    connection: ConnectionType,
    clock: &'clock ClockType,
}

impl<ConnectionType, ClockType> Layer for Session<'_, ConnectionType, ClockType> {
    type Layer = ApplicationLayer;
}

impl<'clock, ConnectionType, ClockType> From<(ConnectionType, &'clock ClockType)>
    for Session<'clock, ConnectionType, ClockType>
{
    fn from((connection, clock): (ConnectionType, &'clock ClockType)) -> Self {
        Self { connection, clock }
    }
}

impl<ConnectionType: Connection, ClockType: Clock> Session<'_, ConnectionType, ClockType> {
    const DRAIN_LIMIT: Duration = Duration::from_millis(10);
    const RESPONSE_LIMIT: Duration = Duration::from_secs(1);
    const RESPONSE_COUNT: usize = 8;
    const ACTIVATION_LIMIT: Duration = Duration::from_secs(3);
    const ACTIVATION_INTERVAL: Duration = Duration::from_millis(50);

    pub(super) fn try_read_listing(&self) -> Result<ProfileListing, SessionError<ConnectionType>> {
        let maybe_active_slot = self.try_read_active_slot()?;
        let profiles = self.try_read_profiles()?;
        ProfileListing::try_from((profiles, maybe_active_slot)).map_err(|error| {
            SwitcherError::Listing {
                error: ListingError::from(error),
            }
        })
    }

    pub(super) fn try_activate_slot(
        &self,
        profile_slot: ProfileSlot,
    ) -> Result<(), SessionError<ConnectionType>> {
        let instructions = [
            Instruction::SessionStart,
            Instruction::ProfileActivation { profile_slot },
            Instruction::ProfileReload { profile_slot },
        ];
        for instruction in instructions {
            self.try_exchange_instruction(instruction)?;
        }
        self.try_await_activation(profile_slot)
    }

    fn try_await_activation(
        &self,
        profile_slot: ProfileSlot,
    ) -> Result<(), SessionError<ConnectionType>> {
        let time_limit = Self::ACTIVATION_LIMIT;
        let deadline = self.clock.elapsed_time() + time_limit;
        loop {
            let slot_outcome = self.try_read_active_slot();
            let activation_error = match slot_outcome {
                Ok(maybe_active_slot) if maybe_active_slot == Some(profile_slot) => return Ok(()),
                Ok(_) => SwitcherError::ActivationAbsence {
                    ordinal: profile_slot.ordinal(),
                    time_limit,
                },
                Err(error) => error,
            };
            if self.clock.elapsed_time() >= deadline {
                return Err(activation_error);
            }
            self.clock.pause_thread(Self::ACTIVATION_INTERVAL);
        }
    }

    fn firmware(&self) -> Firmware {
        Firmware::from(self.connection.firmware())
    }

    fn try_read_active_slot(&self) -> Result<Option<ProfileSlot>, SessionError<ConnectionType>> {
        let firmware = self.firmware();
        self.try_exchange_instruction(Instruction::ActiveProfile)
            .map(|response| response.maybe_active_slot(firmware))
    }

    fn try_read_profiles(&self) -> Result<Vec<Profile>, SessionError<ConnectionType>> {
        match self.firmware() {
            Firmware::Arm => self.try_probe_profiles(),
            Firmware::Standard => {
                let response = self.try_exchange_instruction(Instruction::ProfileCount)?;
                match response.maybe_profile_count() {
                    Some(profile_count) => self.try_read_counted_profiles(profile_count),
                    None => self.try_probe_profiles(),
                }
            }
        }
    }

    fn try_probe_profiles(&self) -> Result<Vec<Profile>, SessionError<ConnectionType>> {
        let mut profiles = Vec::new();
        for profile_slot in (0..Firmware::SLOT_COUNT).map(ProfileSlot::from) {
            match self.try_read_slot_occupancy(profile_slot)? {
                SlotOccupancy::Profile { profile_name } => {
                    let profile = Profile::from((profile_slot, profile_name));
                    profiles.push(profile);
                }
                SlotOccupancy::Vacancy => break,
            }
        }
        Ok(profiles)
    }

    fn try_read_counted_profiles(
        &self,
        profile_count: u8,
    ) -> Result<Vec<Profile>, SessionError<ConnectionType>> {
        (0..profile_count)
            .map(ProfileSlot::from)
            .map(|profile_slot| {
                let slot_occupancy = self.try_read_slot_occupancy(profile_slot)?;
                let profile_name = match slot_occupancy {
                    SlotOccupancy::Profile { profile_name } => profile_name,
                    SlotOccupancy::Vacancy => ProfileName::default(),
                };
                Ok(Profile::from((profile_slot, profile_name)))
            })
            .collect()
    }

    fn try_read_slot_occupancy(
        &self,
        profile_slot: ProfileSlot,
    ) -> Result<SlotOccupancy, SessionError<ConnectionType>> {
        self.try_exchange_instruction(Instruction::ProfileMetadata { profile_slot })
            .map(|response| SlotOccupancy::from(&response))
    }

    fn try_exchange_instruction(
        &self,
        instruction: Instruction,
    ) -> Result<Response, SessionError<ConnectionType>> {
        self.try_drain_responses()?;
        let firmware = self.firmware();
        let instruction_code = instruction.instruction_code();
        let packet = keyboard::packet::Packet::from(Packet::from((firmware, instruction)));
        self.connection.try_send_packet(&packet)?;
        for _ in 0..Self::RESPONSE_COUNT {
            let response = self.try_read_response(Self::RESPONSE_LIMIT)?;
            let maybe_instruction_code = response.maybe_instruction_code();
            if maybe_instruction_code.is_none() || maybe_instruction_code == Some(instruction_code)
            {
                return Ok(response);
            }
        }
        let response_count = Self::RESPONSE_COUNT;
        Err(SwitcherError::ResponseAbsence { response_count })
    }

    fn try_drain_responses(&self) -> Result<(), SessionError<ConnectionType>> {
        while self
            .try_read_response(Self::DRAIN_LIMIT)?
            .maybe_instruction_code()
            .is_some()
        {}
        Ok(())
    }

    fn try_read_response(
        &self,
        time_limit: Duration,
    ) -> Result<Response, SessionError<ConnectionType>> {
        let response_length = self.firmware().response_length();
        let response = self
            .connection
            .try_read_response(response_length, time_limit)?;
        Ok(Response::from(response))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::clock::tests::fixture::FixtureClock;
    use crate::keyboard::tests::fixture::{FixtureError, FixtureKeyboard, keyboard_factory};
    use wootswitch_core_profile::listing;

    mod helper {
        use super::*;

        pub(super) fn names_factory(
            keyboard: FixtureKeyboard,
        ) -> Result<Vec<String>, SwitcherError<FixtureError>> {
            let clock = FixtureClock::default();
            let session = Session::from((keyboard, &clock));
            session.try_read_listing().map(|profile_listing| {
                profile_listing
                    .profiles()
                    .iter()
                    .map(|profile| profile.profile_name().to_string())
                    .collect()
            })
        }

        pub(super) fn try_activate_slot(
            keyboard: &FixtureKeyboard,
        ) -> Result<(), SwitcherError<FixtureError>> {
            let clock = FixtureClock::default();
            let session = Session::from((keyboard.clone(), &clock));
            session.try_activate_slot(ProfileSlot::from(2))
        }
    }

    #[test]
    fn both_firmwares_yield_the_names_of_their_profiles() {
        let keyboards = [
            keyboard::firmware::Firmware::Arm,
            keyboard::firmware::Firmware::Standard,
        ]
        .map(keyboard_factory);

        let names = keyboards.map(helper::names_factory);

        let expectation = Ok(["Coding", "CS2", "WC3"].map(String::from).to_vec());
        assert_eq!(names, [expectation.clone(), expectation]);
    }

    #[test]
    fn only_the_standard_firmware_counts_its_profiles() {
        let keyboards = [
            keyboard::firmware::Firmware::Arm,
            keyboard::firmware::Firmware::Standard,
        ]
        .map(keyboard_factory);

        let names = keyboards.clone().map(helper::names_factory);

        assert!(names.iter().all(Result::is_ok));
        assert_eq!(keyboards[0].instruction_codes(), [11, 55, 55, 55, 55]);
        assert_eq!(keyboards[1].instruction_codes(), [11, 9, 55, 55, 55]);
    }

    #[test]
    fn a_counted_slot_without_a_name_is_a_profile_with_an_empty_name() {
        let mut keyboard = keyboard_factory(keyboard::firmware::Firmware::Standard);
        keyboard.profile_count = 4;

        let names = helper::names_factory(keyboard);

        let expectation = ["Coding", "CS2", "WC3", ""].map(String::from).to_vec();
        assert_eq!(names, Ok(expectation));
    }

    #[test]
    fn a_standard_firmware_without_a_valid_count_is_probed() {
        let mut keyboard = keyboard_factory(keyboard::firmware::Firmware::Standard);
        keyboard.profile_count = 0;

        let names = helper::names_factory(keyboard);

        assert_eq!(names.unwrap().len(), 3);
    }

    #[test]
    fn a_keyboard_with_a_profile_in_every_slot_is_probed_to_its_end() {
        let mut keyboard = keyboard_factory(keyboard::firmware::Firmware::Arm);
        keyboard.profile_names = vec!["Coding"; 8];

        let names = helper::names_factory(keyboard);

        assert_eq!(names.unwrap().len(), 8);
    }

    #[test]
    fn a_keyboard_without_a_profile_is_an_error() {
        let mut keyboard = keyboard_factory(keyboard::firmware::Firmware::Arm);
        keyboard.profile_names = Vec::new();

        let names = helper::names_factory(keyboard);

        let error = ListingError::from(listing::error::ListingError::ProfileAbsence);
        assert_eq!(names, Err(SwitcherError::Listing { error }));
    }

    #[test]
    fn a_response_to_another_instruction_is_passed_over() {
        let mut keyboard = keyboard_factory(keyboard::firmware::Firmware::Arm);
        keyboard.response_count = 7;

        let names = helper::names_factory(keyboard);

        assert_eq!(names.unwrap().len(), 3);
    }

    #[test]
    fn a_keyboard_that_only_responds_to_other_instructions_is_an_error() {
        let mut keyboard = keyboard_factory(keyboard::firmware::Firmware::Arm);
        keyboard.response_count = 8;

        let names = helper::names_factory(keyboard);

        assert_eq!(
            names,
            Err(SwitcherError::ResponseAbsence { response_count: 8 })
        );
    }

    #[test]
    fn an_error_of_the_connection_ends_the_listing_wherever_it_occurs() {
        let errors = [
            FixtureError::DrainLimit,
            FixtureError::Packet {
                instruction_code: 11,
            },
            FixtureError::Response {
                instruction_code: 11,
            },
            FixtureError::Packet {
                instruction_code: 9,
            },
            FixtureError::Packet {
                instruction_code: 55,
            },
        ];

        let outcomes = errors.map(|error| {
            let mut keyboard = keyboard_factory(keyboard::firmware::Firmware::Standard);
            keyboard.keyboard_errors = vec![error];
            helper::names_factory(keyboard)
        });

        assert_eq!(
            outcomes,
            errors.map(|error| Err(SwitcherError::from(error)))
        );
    }

    #[test]
    fn an_error_of_the_connection_ends_the_probe_of_the_slots() {
        let error = FixtureError::Packet {
            instruction_code: 55,
        };
        let mut keyboard = keyboard_factory(keyboard::firmware::Firmware::Arm);
        keyboard.keyboard_errors = vec![error];

        let names = helper::names_factory(keyboard);

        assert_eq!(names, Err(SwitcherError::from(error)));
    }

    #[test]
    fn an_activation_starts_a_session_activates_reloads_and_reads_the_slot() {
        let keyboard = keyboard_factory(keyboard::firmware::Firmware::Arm);

        let outcome = helper::try_activate_slot(&keyboard);

        assert_eq!(outcome, Ok(()));
        assert_eq!(keyboard.instruction_codes(), [33, 23, 38, 11]);
    }

    #[test]
    fn an_activation_the_keyboard_never_reports_is_an_error_after_the_limit() {
        let mut keyboard = keyboard_factory(keyboard::firmware::Firmware::Arm);
        keyboard.activation_absence = true;

        let outcome = helper::try_activate_slot(&keyboard);

        let expectation = Err(SwitcherError::ActivationAbsence {
            ordinal: 3,
            time_limit: Duration::from_secs(3),
        });
        assert_eq!(outcome, expectation);
        assert_eq!(keyboard.instruction_codes().len(), 64);
    }

    #[test]
    fn a_keyboard_that_is_silent_about_its_active_slot_never_reports_the_activation() {
        let mut keyboard = keyboard_factory(keyboard::firmware::Firmware::Arm);
        keyboard.response_absences = vec![11];

        let outcome = helper::try_activate_slot(&keyboard);

        assert!(matches!(
            outcome,
            Err(SwitcherError::ActivationAbsence { .. })
        ));
    }

    #[test]
    fn an_error_of_the_connection_ends_the_activation() {
        let errors = [33, 11].map(|instruction_code| FixtureError::Packet { instruction_code });

        let outcomes = errors.map(|error| {
            let mut keyboard = keyboard_factory(keyboard::firmware::Firmware::Arm);
            keyboard.keyboard_errors = vec![error];
            helper::try_activate_slot(&keyboard)
        });

        assert_eq!(
            outcomes,
            errors.map(|error| Err(SwitcherError::from(error)))
        );
    }
}
