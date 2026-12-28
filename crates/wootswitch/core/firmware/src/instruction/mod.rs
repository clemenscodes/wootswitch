use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use wootswitch_core_profile::slot::ProfileSlot;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub enum Instruction {
    ProfileCount,
    ActiveProfile,
    ProfileActivation { profile_slot: ProfileSlot },
    SessionStart,
    ProfileReload { profile_slot: ProfileSlot },
    ProfileMetadata { profile_slot: ProfileSlot },
}

impl Layer for Instruction {
    type Layer = DomainLayer;
}

impl ValueObject for Instruction {}

impl Instruction {
    pub fn instruction_code(&self) -> u8 {
        match self {
            Self::ProfileCount => 9,
            Self::ActiveProfile => 11,
            Self::ProfileActivation { .. } => 23,
            Self::SessionStart => 33,
            Self::ProfileReload { .. } => 38,
            Self::ProfileMetadata { .. } => 55,
        }
    }

    pub fn maybe_profile_slot(&self) -> Option<ProfileSlot> {
        match self {
            Self::ProfileCount | Self::ActiveProfile | Self::SessionStart => None,
            Self::ProfileActivation { profile_slot }
            | Self::ProfileReload { profile_slot }
            | Self::ProfileMetadata { profile_slot } => Some(*profile_slot),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_instruction_has_the_code_and_the_slot_the_firmware_expects() {
        let profile_slot = ProfileSlot::from(3);
        let instructions = [
            Instruction::ProfileCount,
            Instruction::ActiveProfile,
            Instruction::ProfileActivation { profile_slot },
            Instruction::SessionStart,
            Instruction::ProfileReload { profile_slot },
            Instruction::ProfileMetadata { profile_slot },
        ];

        let instruction_codes = instructions.map(|instruction| instruction.instruction_code());
        let profile_slots = instructions.map(|instruction| instruction.maybe_profile_slot());

        let slot = Some(profile_slot);
        assert_eq!(instruction_codes, [9, 11, 23, 33, 38, 55]);
        assert_eq!(profile_slots, [None, None, slot, None, slot, slot]);
    }
}
