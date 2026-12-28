pub mod connection;
pub mod firmware;
pub mod packet;
pub mod response;

use crate::keyboard::connection::Connection;
use domain_driven_design_application::port::DrivenPort;

pub trait Keyboard: DrivenPort {
    type KeyboardError;
    type Connection: Connection<KeyboardError = Self::KeyboardError>;

    fn try_open_connection(&self) -> Result<Self::Connection, Self::KeyboardError>;
}

#[cfg(any(test, feature = "fixture"))]
pub mod tests {
    pub mod fixture {
        use crate::keyboard::Keyboard;
        use crate::keyboard::connection::Connection;
        use crate::keyboard::firmware::Firmware;
        use crate::keyboard::packet::Packet;
        use crate::keyboard::response::Response;
        use domain_driven_design_application::adapter::Adapter;
        use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
        use domain_driven_design_application::port::{DrivenPort, Port};
        use std::collections::VecDeque;
        use std::fmt;
        use std::sync::{Arc, Mutex};
        use std::time::Duration;

        const DRAIN_LIMIT: Duration = Duration::from_millis(10);

        #[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
        pub enum FixtureError {
            Connection,
            DrainLimit,
            Packet { instruction_code: u8 },
            Response { instruction_code: u8 },
        }

        impl fmt::Display for FixtureError {
            fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                write!(formatter, "the keyboard is broken")
            }
        }

        impl core::error::Error for FixtureError {}

        #[derive(Clone, Debug)]
        pub struct FixtureKeyboard {
            pub firmware: Firmware,
            pub profile_names: Vec<&'static str>,
            pub profile_count: u8,
            pub keyboard_errors: Vec<FixtureError>,
            pub response_absences: Vec<u8>,
            pub activation_absence: bool,
            pub response_count: usize,
            pub active_slot: Arc<Mutex<u8>>,
            pub instruction_codes: Arc<Mutex<Vec<u8>>>,
            pub responses: Arc<Mutex<VecDeque<Vec<u8>>>>,
        }

        impl FixtureKeyboard {
            pub fn instruction_codes(&self) -> Vec<u8> {
                self.instruction_codes.lock().unwrap().clone()
            }

            fn payload(&self, instruction_code: u8, slot_index: u8) -> Vec<u8> {
                match instruction_code {
                    9 => vec![self.profile_count],
                    11 => vec![*self.active_slot.lock().unwrap(); 3],
                    55 => {
                        let profile_names = &self.profile_names;
                        profile_names
                            .get(usize::from(slot_index))
                            .map_or(vec![0], |name| {
                                let name_length = u8::try_from(name.len()).unwrap();
                                let mut payload = vec![name_length + 2, 0, 0x0A, name_length];
                                payload.extend_from_slice(name.as_bytes());
                                payload
                            })
                    }
                    _ => Vec::new(),
                }
            }

            fn slot_index(&self, packet: &Packet) -> u8 {
                let firmware = wootswitch_core_firmware::Firmware::from(self.firmware);
                packet.bytes()[firmware.slot_offset()]
            }
        }

        impl Layer for FixtureKeyboard {
            type Layer = InfrastructureLayer;
        }

        impl Adapter for FixtureKeyboard {}

        impl Port for FixtureKeyboard {}

        impl DrivenPort for FixtureKeyboard {}

        impl Keyboard for FixtureKeyboard {
            type KeyboardError = FixtureError;
            type Connection = Self;

            fn try_open_connection(&self) -> Result<Self::Connection, Self::KeyboardError> {
                let keyboard_error = FixtureError::Connection;
                if self.keyboard_errors.contains(&keyboard_error) {
                    return Err(keyboard_error);
                }
                Ok(self.clone())
            }
        }

        impl Connection for FixtureKeyboard {
            type KeyboardError = FixtureError;

            fn firmware(&self) -> Firmware {
                self.firmware
            }

            fn try_send_packet(&self, packet: &Packet) -> Result<(), Self::KeyboardError> {
                let instruction_code = packet.bytes()[3];
                let keyboard_error = FixtureError::Packet { instruction_code };
                if self.keyboard_errors.contains(&keyboard_error) {
                    return Err(keyboard_error);
                }
                self.instruction_codes
                    .lock()
                    .unwrap()
                    .push(instruction_code);
                let slot_index = self.slot_index(packet);
                if instruction_code == 23 && !self.activation_absence {
                    *self.active_slot.lock().unwrap() = slot_index;
                }
                let mut responses = self.responses.lock().unwrap();
                responses.extend(vec![vec![1, 0xD1, 0xDA, 0, 0x88]; self.response_count]);
                if !self.response_absences.contains(&instruction_code) {
                    let mut response = vec![1, 0xD1, 0xDA, instruction_code, 0x88];
                    response.extend(self.payload(instruction_code, slot_index));
                    responses.push_back(response.clone());
                    responses.push_back(response);
                }
                Ok(())
            }

            fn try_read_response(
                &self,
                _: usize,
                time_limit: Duration,
            ) -> Result<Response, Self::KeyboardError> {
                let instruction_codes = self.instruction_codes();
                let keyboard_error = match instruction_codes.last().copied() {
                    Some(instruction_code) if time_limit > DRAIN_LIMIT => {
                        FixtureError::Response { instruction_code }
                    }
                    Some(_) | None => FixtureError::DrainLimit,
                };
                if self.keyboard_errors.contains(&keyboard_error) {
                    return Err(keyboard_error);
                }
                let mut responses = self.responses.lock().unwrap();
                let bytes = responses.pop_front().unwrap_or_default();
                Ok(Response::from(bytes))
            }
        }

        pub fn arm_keyboard_factory() -> FixtureKeyboard {
            keyboard_factory(Firmware::Arm)
        }

        pub fn keyboard_factory(firmware: Firmware) -> FixtureKeyboard {
            FixtureKeyboard {
                firmware,
                profile_names: vec!["Coding", "CS2", "WC3"],
                profile_count: 3,
                keyboard_errors: Vec::new(),
                response_absences: Vec::new(),
                activation_absence: false,
                response_count: 0,
                active_slot: Arc::default(),
                instruction_codes: Arc::default(),
                responses: Arc::default(),
            }
        }
    }
}
