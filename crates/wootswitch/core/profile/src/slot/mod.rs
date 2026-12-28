use core::fmt;
use domain_driven_design_application::identifier::Identifier;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub struct ProfileSlot {
    slot_index: u8,
}

impl Layer for ProfileSlot {
    type Layer = DomainLayer;
}

impl ValueObject for ProfileSlot {}

impl Identifier for ProfileSlot {}

impl ProfileSlot {
    pub fn slot_index(&self) -> u8 {
        self.slot_index
    }

    pub fn ordinal(&self) -> u16 {
        u16::from(self.slot_index) + 1
    }
}

impl From<u8> for ProfileSlot {
    fn from(slot_index: u8) -> Self {
        Self { slot_index }
    }
}

impl fmt::Display for ProfileSlot {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}", self.ordinal())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::string::ToString;

    #[test]
    fn a_slot_counts_from_zero_and_its_ordinal_from_one() {
        let slot_index: u8 = 7;

        let profile_slot = ProfileSlot::from(slot_index);

        assert_eq!(profile_slot.slot_index(), 7);
        assert_eq!(profile_slot.ordinal(), 8);
        assert_eq!(profile_slot.to_string(), "8");
    }

    #[test]
    fn the_greatest_slot_has_an_ordinal_too() {
        let profile_slot = ProfileSlot::from(u8::MAX);

        let ordinal = profile_slot.ordinal();

        assert_eq!(ordinal, 256);
    }
}
