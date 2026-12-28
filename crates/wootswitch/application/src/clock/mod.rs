use domain_driven_design_application::port::DrivenPort;
use std::time::Duration;

pub trait Clock: DrivenPort {
    fn elapsed_time(&self) -> Duration;

    fn pause_thread(&self, duration: Duration);
}

#[cfg(any(test, feature = "fixture"))]
pub mod tests {
    pub mod fixture {
        use crate::clock::Clock;
        use domain_driven_design_application::adapter::Adapter;
        use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
        use domain_driven_design_application::port::{DrivenPort, Port};
        use std::sync::Mutex;
        use std::time::Duration;

        #[derive(Debug, Default)]
        pub struct FixtureClock {
            elapsed_time: Mutex<Duration>,
        }

        impl Layer for FixtureClock {
            type Layer = InfrastructureLayer;
        }

        impl Adapter for FixtureClock {}

        impl Port for FixtureClock {}

        impl DrivenPort for FixtureClock {}

        impl Clock for FixtureClock {
            fn elapsed_time(&self) -> Duration {
                *self.elapsed_time.lock().unwrap()
            }

            fn pause_thread(&self, duration: Duration) {
                *self.elapsed_time.lock().unwrap() += duration;
            }
        }
    }
}
