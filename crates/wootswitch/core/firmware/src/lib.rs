#![no_std]

extern crate alloc;

pub mod instruction;
pub mod occupancy;
pub mod packet;
pub mod response;

use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub enum Firmware {
    Standard,
    Arm,
}

impl Layer for Firmware {
    type Layer = DomainLayer;
}

impl ValueObject for Firmware {}

impl Firmware {
    pub const SLOT_COUNT: u8 = 8;

    pub fn report_identifier(&self) -> u8 {
        match self {
            Self::Standard => 0,
            Self::Arm => 1,
        }
    }

    pub fn protocol_code(&self) -> u8 {
        match self {
            Self::Standard => 0xD0,
            Self::Arm => 0xD1,
        }
    }

    pub fn response_length(&self) -> usize {
        match self {
            Self::Standard => 256,
            Self::Arm => 33,
        }
    }

    pub fn slot_offset(&self) -> usize {
        match self {
            Self::Standard => 7,
            Self::Arm => 4,
        }
    }

    pub fn active_slot_offset(&self) -> usize {
        match self {
            Self::Standard => 0,
            Self::Arm => 2,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_response_of_each_firmware_has_its_own_length() {
        let firmwares = [Firmware::Standard, Firmware::Arm];

        let response_lengths = firmwares.map(|firmware| firmware.response_length());

        assert_eq!(response_lengths, [256, 33]);
    }
}
