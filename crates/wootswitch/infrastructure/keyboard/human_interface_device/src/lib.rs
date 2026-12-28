pub mod connection;
pub mod lock;
mod usage_page;

mod error;

pub use error::KeyboardError;

use crate::connection::Connection;
use crate::lock::KeyboardLock;
use crate::lock::path::LockPath;
use domain_driven_design_application::adapter::Adapter;
use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use domain_driven_design_application::port::{DrivenPort, Port};
use hidapi::HidApi;
use wootswitch_application::keyboard;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Keyboard {
    lock_path: LockPath,
}

impl Layer for Keyboard {
    type Layer = InfrastructureLayer;
}

impl Adapter for Keyboard {}

impl Port for Keyboard {}

impl DrivenPort for Keyboard {}

impl From<LockPath> for Keyboard {
    fn from(lock_path: LockPath) -> Self {
        Self { lock_path }
    }
}

impl keyboard::Keyboard for Keyboard {
    type KeyboardError = KeyboardError;
    type Connection = Connection;

    fn try_open_connection(&self) -> Result<Connection, KeyboardError> {
        KeyboardLock::try_from(&self.lock_path).and_then(|keyboard_lock| {
            let initialization = HidApi::new();
            KeyboardError::try_convert_initialization(initialization)
                .and_then(|interface| Connection::try_from((interface, keyboard_lock)))
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use domain_driven_design_application::query::SynchronousQueryHandler;
    use std::env::var_os;
    use wootswitch_application::clock::tests::fixture::FixtureClock;
    use wootswitch_application::keyboard::Keyboard as KeyboardPort;
    use wootswitch_application::listing::query::ListingQuery;
    use wootswitch_application::switcher::ProfileSwitcher;

    #[test]
    fn the_connected_keyboard_lists_its_profiles_and_the_active_one() {
        let lock_path = LockPath::from(var_os("XDG_RUNTIME_DIR"));
        let keyboard = Keyboard::from(lock_path);
        let profile_switcher = ProfileSwitcher::from((keyboard, FixtureClock::default()));

        let profile_listing = profile_switcher
            .resolve_query(ListingQuery::from(()))
            .unwrap();

        assert!(!profile_listing.profiles().is_empty());
        assert!(profile_listing.maybe_active_profile().is_some());
    }

    #[test]
    fn a_connection_reads_as_its_firmware_and_its_lock() {
        let lock_path = LockPath::from(var_os("XDG_RUNTIME_DIR"));
        let keyboard = Keyboard::from(lock_path);

        let connection = keyboard.try_open_connection().unwrap();

        let text = format!("{connection:?}");
        assert!(text.starts_with("Connection { firmware: "));
    }
}
