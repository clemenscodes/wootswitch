use crate::Firmware;
use crate::instruction::Instruction;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct Packet {
    bytes: [u8; Self::PACKET_LENGTH],
}

impl Layer for Packet {
    type Layer = DomainLayer;
}

impl ValueObject for Packet {}

impl From<(Firmware, Instruction)> for Packet {
    fn from((firmware, instruction): (Firmware, Instruction)) -> Self {
        let mut bytes = [0; Self::PACKET_LENGTH];
        bytes[0] = firmware.report_identifier();
        bytes[1] = firmware.protocol_code();
        bytes[2] = Self::CHANNEL_CODE;
        bytes[3] = instruction.instruction_code();
        if let Some(profile_slot) = instruction.maybe_profile_slot() {
            bytes[firmware.slot_offset()] = profile_slot.slot_index();
        }
        Self { bytes }
    }
}

impl Packet {
    const PACKET_LENGTH: usize = 8;
    const CHANNEL_CODE: u8 = 0xDA;

    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use wootswitch_core_profile::slot::ProfileSlot;

    #[test]
    fn a_packet_without_a_slot_ends_in_zeros() {
        let instruction = Instruction::SessionStart;

        let packets = [Firmware::Standard, Firmware::Arm]
            .map(|firmware| Packet::from((firmware, instruction)));

        assert_eq!(packets[0].bytes(), [0x00, 0xD0, 0xDA, 33, 0, 0, 0, 0]);
        assert_eq!(packets[1].bytes(), [0x01, 0xD1, 0xDA, 33, 0, 0, 0, 0]);
    }

    #[test]
    fn a_packet_contains_its_slot_where_its_firmware_reads_it() {
        let profile_slot = ProfileSlot::from(3);
        let instruction = Instruction::ProfileActivation { profile_slot };

        let packets = [Firmware::Standard, Firmware::Arm]
            .map(|firmware| Packet::from((firmware, instruction)));

        assert_eq!(packets[0].bytes(), [0x00, 0xD0, 0xDA, 23, 0, 0, 0, 3]);
        assert_eq!(packets[1].bytes(), [0x01, 0xD1, 0xDA, 23, 3, 0, 0, 0]);
    }
}
