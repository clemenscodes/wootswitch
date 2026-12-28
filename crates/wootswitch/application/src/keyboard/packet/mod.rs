use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use wootswitch_core_firmware::packet;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Packet {
    bytes: Vec<u8>,
}

impl Layer for Packet {
    type Layer = ApplicationLayer;
}

impl Packet {
    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }
}

impl From<packet::Packet> for Packet {
    fn from(packet: packet::Packet) -> Self {
        let bytes = Vec::from(packet.bytes());
        Self { bytes }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use wootswitch_core_firmware::Firmware;
    use wootswitch_core_firmware::instruction::Instruction;

    #[test]
    fn a_packet_contains_the_bytes_of_the_one_of_the_core() {
        let core_packet = packet::Packet::from((Firmware::Arm, Instruction::SessionStart));

        let packet = Packet::from(core_packet);

        assert_eq!(packet.bytes(), core_packet.bytes());
    }
}
