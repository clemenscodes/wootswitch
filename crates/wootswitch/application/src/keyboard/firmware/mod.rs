use domain_driven_design_application::layer::{ApplicationLayer, Layer};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub enum Firmware {
    Standard,
    Arm,
}

impl Layer for Firmware {
    type Layer = ApplicationLayer;
}

impl From<Firmware> for wootswitch_core_firmware::Firmware {
    fn from(firmware: Firmware) -> Self {
        match firmware {
            Firmware::Standard => Self::Standard,
            Firmware::Arm => Self::Arm,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_firmware_becomes_the_one_of_the_core() {
        let firmwares = [Firmware::Standard, Firmware::Arm];

        let core_firmwares = firmwares.map(wootswitch_core_firmware::Firmware::from);

        let expectation = [
            wootswitch_core_firmware::Firmware::Standard,
            wootswitch_core_firmware::Firmware::Arm,
        ];
        assert_eq!(core_firmwares, expectation);
    }
}
