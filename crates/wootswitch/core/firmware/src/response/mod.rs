use crate::Firmware;
use alloc::vec::Vec;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use wootswitch_core_profile::slot::ProfileSlot;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct Response {
    bytes: Vec<u8>,
}

impl Layer for Response {
    type Layer = DomainLayer;
}

impl ValueObject for Response {}

impl From<Vec<u8>> for Response {
    fn from(bytes: Vec<u8>) -> Self {
        Self { bytes }
    }
}

impl Response {
    const INSTRUCTION_OFFSET: usize = 3;
    const PAYLOAD_OFFSET: usize = 5;

    pub fn maybe_instruction_code(&self) -> Option<u8> {
        self.bytes.get(Self::INSTRUCTION_OFFSET).copied()
    }

    pub fn payload(&self) -> &[u8] {
        self.bytes.get(Self::PAYLOAD_OFFSET..).unwrap_or_default()
    }

    pub fn maybe_active_slot(&self, firmware: Firmware) -> Option<ProfileSlot> {
        let slot_offset = firmware.active_slot_offset();
        self.payload()
            .get(slot_offset)
            .copied()
            .map(ProfileSlot::from)
    }

    pub fn maybe_profile_count(&self) -> Option<u8> {
        let maybe_profile_count = self.payload().first().copied();
        maybe_profile_count
            .filter(|profile_count| (1..=Firmware::SLOT_COUNT).contains(profile_count))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::instruction::Instruction;
    use alloc::vec;

    mod fixture {
        use super::*;

        pub(super) fn response_factory(instruction: Instruction, payload: &[u8]) -> Response {
            let mut bytes = vec![1, 0xD1, 0xDA, instruction.instruction_code(), 0x88];
            bytes.extend_from_slice(payload);
            Response::from(bytes)
        }
    }

    #[test]
    fn a_response_without_a_byte_names_no_instruction() {
        let response = Response::default();

        let maybe_instruction_code = response.maybe_instruction_code();

        assert_eq!(maybe_instruction_code, None);
        assert!(response.payload().is_empty());
    }

    #[test]
    fn a_response_that_ends_in_front_of_its_payload_has_an_empty_payload() {
        let responses = [&[1, 0xD1, 0xDA][..], &[1, 0xD1, 0xDA, 11, 0x88]]
            .map(|bytes| Response::from(Vec::from(bytes)));

        let payloads = responses.map(|response| response.payload().to_vec());

        assert_eq!(payloads, [vec![], vec![]]);
    }

    #[test]
    fn a_response_echoes_its_instruction_in_front_of_its_payload() {
        let instruction = Instruction::ActiveProfile;

        let response = fixture::response_factory(instruction, &[10, 20]);

        assert_eq!(response.maybe_instruction_code(), Some(11));
        assert_eq!(response.payload(), [10, 20]);
    }

    #[test]
    fn the_active_slot_is_where_the_firmware_writes_it() {
        let response = fixture::response_factory(Instruction::ActiveProfile, &[4, 0, 2]);

        let active_slots = [Firmware::Standard, Firmware::Arm]
            .map(|firmware| response.maybe_active_slot(firmware));

        assert_eq!(active_slots, [4, 2].map(ProfileSlot::from).map(Some));
    }

    #[test]
    fn a_profile_count_is_a_count_only_between_one_and_the_slots() {
        let responses = [&[0][..], &[1], &[8], &[9], &[]]
            .map(|payload| fixture::response_factory(Instruction::ProfileCount, payload));

        let profile_counts = responses.map(|response| response.maybe_profile_count());

        assert_eq!(profile_counts, [None, Some(1), Some(8), None, None]);
    }
}
