use crate::Firmware;
use domain_driven_design_core::layer::{DomainLayer, Layer};
use domain_driven_design_core::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct UsagePage {
    page_code: u16,
}

impl Layer for UsagePage {
    type Layer = DomainLayer;
}

impl ValueObject for UsagePage {}

impl From<u16> for UsagePage {
    fn from(page_code: u16) -> Self {
        Self { page_code }
    }
}

impl UsagePage {
    const STANDARD_PAGE_CODE: u16 = 0x1337;
    const ARM_PAGE_CODE: u16 = 0xFF55;

    pub fn maybe_firmware(&self) -> Option<Firmware> {
        match self.page_code {
            Self::STANDARD_PAGE_CODE => Some(Firmware::Standard),
            Self::ARM_PAGE_CODE => Some(Firmware::Arm),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_two_pages_of_the_commands_name_a_firmware() {
        let usage_pages = [0x1337, 0xFF55, 0x0001].map(UsagePage::from);

        let firmwares = usage_pages.map(|usage_page| usage_page.maybe_firmware());

        assert_eq!(
            firmwares,
            [Some(Firmware::Standard), Some(Firmware::Arm), None]
        );
    }
}
