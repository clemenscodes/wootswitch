use crate::keyboard::firmware::Firmware;
use crate::keyboard::packet::Packet;
use crate::keyboard::response::Response;
use domain_driven_design_application::port::DrivenPort;
use std::time::Duration;

pub trait Connection: DrivenPort {
    type KeyboardError;

    fn firmware(&self) -> Firmware;

    fn try_send_packet(&self, packet: &Packet) -> Result<(), Self::KeyboardError>;

    fn try_read_response(
        &self,
        response_length: usize,
        time_limit: Duration,
    ) -> Result<Response, Self::KeyboardError>;
}
