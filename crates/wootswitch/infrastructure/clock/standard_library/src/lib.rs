use domain_driven_design_application::adapter::Adapter;
use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use domain_driven_design_application::port::{DrivenPort, Port};
use std::thread::sleep;
use std::time::{Duration, Instant};
use wootswitch_application::clock;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct Clock {
    start_instant: Instant,
}

impl Layer for Clock {
    type Layer = InfrastructureLayer;
}

impl Adapter for Clock {}

impl Port for Clock {}

impl DrivenPort for Clock {}

impl From<()> for Clock {
    fn from(_: ()) -> Self {
        let start_instant = Instant::now();
        Self { start_instant }
    }
}

impl clock::Clock for Clock {
    fn elapsed_time(&self) -> Duration {
        self.start_instant.elapsed()
    }

    fn pause_thread(&self, duration: Duration) {
        sleep(duration);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use wootswitch_application::clock::Clock as ClockPort;

    #[test]
    fn a_pause_lets_at_least_its_duration_elapse() {
        let clock = Clock::from(());
        let duration = Duration::from_millis(2);

        clock.pause_thread(duration);

        assert!(clock.elapsed_time() >= duration);
    }
}
