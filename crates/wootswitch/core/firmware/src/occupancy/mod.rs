use crate::response::Response;
use alloc::string::String;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use wootswitch_core_profile::name::ProfileName;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum SlotOccupancy {
    Profile { profile_name: ProfileName },
    Vacancy,
}

impl Layer for SlotOccupancy {
    type Layer = DomainLayer;
}

impl ValueObject for SlotOccupancy {}

impl SlotOccupancy {
    const VACANCY_LENGTH: u8 = 0;
    const NAME_TAG: u8 = 0x0A;
}

impl From<&Response> for SlotOccupancy {
    fn from(response: &Response) -> Self {
        match response.payload() {
            [Self::VACANCY_LENGTH, ..] => Self::Vacancy,
            [_, _, Self::NAME_TAG, name_length, name_bytes @ ..] => {
                let name_length = usize::from(*name_length);
                match name_bytes.get(..name_length).map(str::from_utf8) {
                    Some(Ok(text)) => Self::Profile {
                        profile_name: ProfileName::from(String::from(text)),
                    },
                    Some(Err(_)) | None => Self::Vacancy,
                }
            }
            [..] => Self::Vacancy,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::vec;

    mod fixture {
        use super::*;

        pub(super) fn occupancy_factory(payload: &[u8]) -> SlotOccupancy {
            let mut bytes = vec![1, 0xD1, 0xDA, 55, 0x88];
            bytes.extend_from_slice(payload);
            let response = Response::from(bytes);
            SlotOccupancy::from(&response)
        }
    }

    #[test]
    fn metadata_with_a_name_is_a_profile_of_that_name() {
        let payload = [5, 0, 0x0A, 3, b'C', b'S', b'2', 0, 0];

        let slot_occupancy = fixture::occupancy_factory(&payload);

        let profile_name = ProfileName::from(String::from("CS2"));
        assert_eq!(slot_occupancy, SlotOccupancy::Profile { profile_name });
    }

    #[test]
    fn metadata_without_a_readable_name_is_a_vacancy() {
        let payloads: [&[u8]; 6] = [
            &[],
            &[0, 0, 0x0A, 1, b'C'],
            &[3, 0, 0x0B, 1, b'C'],
            &[1, 0, 0x0A],
            &[5, 0, 0x0A, 3, b'C'],
            &[4, 0, 0x0A, 2, 0xFF, 0xFE],
        ];

        let slot_occupancies = payloads.map(fixture::occupancy_factory);

        assert_eq!(slot_occupancies, [const { SlotOccupancy::Vacancy }; 6]);
    }
}
