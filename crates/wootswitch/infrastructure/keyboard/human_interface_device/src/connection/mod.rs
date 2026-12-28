use crate::error::KeyboardError;
use crate::lock::KeyboardLock;
use crate::usage_page::UsagePage;
use domain_driven_design_application::adapter::Adapter;
use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use domain_driven_design_application::port::{DrivenPort, Port};
use hidapi::{DeviceInfo, HidApi, HidDevice};
use std::fmt;
use std::time::Duration;
use wootswitch_application::keyboard::connection;
use wootswitch_application::keyboard::firmware::Firmware;
use wootswitch_application::keyboard::packet::Packet;
use wootswitch_application::keyboard::response::Response;

pub struct Connection {
    device: HidDevice,
    firmware: Firmware,
    keyboard_lock: KeyboardLock,
}

impl Layer for Connection {
    type Layer = InfrastructureLayer;
}

impl Adapter for Connection {}

impl Port for Connection {}

impl DrivenPort for Connection {}

impl fmt::Debug for Connection {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Connection")
            .field("firmware", &self.firmware)
            .field("keyboard_lock", &self.keyboard_lock)
            .finish_non_exhaustive()
    }
}

impl TryFrom<(HidApi, KeyboardLock)> for Connection {
    type Error = KeyboardError;

    fn try_from((interface, keyboard_lock): (HidApi, KeyboardLock)) -> Result<Self, Self::Error> {
        interface
            .device_list()
            .filter(|information| information.vendor_id() == Self::VENDOR_CODE)
            .find_map(Self::maybe_command_interface)
            .ok_or(KeyboardError::KeyboardAbsence)
            .and_then(|(information, firmware)| {
                let model = information.product_string().unwrap_or("Unknown Wooting");
                let access = information.open_device(&interface);
                KeyboardError::try_convert_access(access, model).map(|device| Self {
                    device,
                    firmware,
                    keyboard_lock,
                })
            })
    }
}

impl Connection {
    const VENDOR_CODE: u16 = 0x31E3;

    fn maybe_command_interface(information: &DeviceInfo) -> Option<(&DeviceInfo, Firmware)> {
        let usage_page = UsagePage::from(information.usage_page());
        usage_page
            .maybe_firmware()
            .map(|firmware| (information, firmware))
    }
}

impl connection::Connection for Connection {
    type KeyboardError = KeyboardError;

    fn firmware(&self) -> Firmware {
        self.firmware
    }

    fn try_send_packet(&self, packet: &Packet) -> Result<(), KeyboardError> {
        self.device
            .send_feature_report(packet.bytes())
            .map_err(KeyboardError::from)
    }

    fn try_read_response(
        &self,
        response_length: usize,
        time_limit: Duration,
    ) -> Result<Response, KeyboardError> {
        let mut bytes = vec![0; response_length];
        let milliseconds = i32::try_from(time_limit.as_millis()).unwrap_or(i32::MAX);
        self.device
            .read_timeout(&mut bytes, milliseconds)
            .map_err(KeyboardError::from)
            .map(|byte_count| {
                bytes.truncate(byte_count);
                Response::from(bytes)
            })
    }
}
