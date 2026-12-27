use domain_driven_design_core::port::DrivenPort;
use std::time::Duration;
use wootswitch_core_firmware::Firmware;
use wootswitch_core_firmware::packet::Packet;
use wootswitch_core_firmware::response::Response;

pub trait Connection: DrivenPort {
    type KeyboardError;

    fn firmware(&self) -> Firmware;

    fn try_send_packet(&self, packet: &Packet) -> Result<(), Self::KeyboardError>;

    fn try_read_response(&self, time_limit: Duration) -> Result<Response, Self::KeyboardError>;
}
