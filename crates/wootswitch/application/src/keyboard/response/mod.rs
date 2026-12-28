use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use wootswitch_core_firmware::response;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct Response {
    bytes: Vec<u8>,
}

impl Layer for Response {
    type Layer = ApplicationLayer;
}

impl From<Vec<u8>> for Response {
    fn from(bytes: Vec<u8>) -> Self {
        Self { bytes }
    }
}

impl From<Response> for response::Response {
    fn from(response: Response) -> Self {
        Self::from(response.bytes)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_response_becomes_the_one_of_the_core_with_the_same_bytes() {
        let bytes = vec![1, 0xD1, 0xDA, 11, 0x88, 2];

        let core_response = response::Response::from(Response::from(bytes.clone()));

        assert_eq!(core_response, response::Response::from(bytes));
    }
}
