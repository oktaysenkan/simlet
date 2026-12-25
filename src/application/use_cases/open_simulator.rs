use crate::{
    application::ports::{Ports, screen::Connection},
    domain::{errors::SimulatorError, value_objects::udid::Udid},
};

/// Starts the simulator if it is not running, then connects to its screen.
pub fn open_simulator(ports: &Ports, udid: &Udid) -> Result<Connection, SimulatorError> {
    ports.simulators.boot(udid)?;
    ports.screens.connect(udid)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::application::use_cases::fakes::Fake;

    #[test]
    fn a_simulator_is_started_before_it_is_connected() {
        let fake = Fake::default();
        assert!(open_simulator(&fake.ports(), &Udid::new("A")).is_ok());
        assert_eq!(fake.calls(), ["boot A", "connect A"]);
    }

    #[test]
    fn a_simulator_that_does_not_start_is_not_connected() {
        let fake = Fake::failing_to_boot();
        assert!(matches!(open_simulator(&fake.ports(), &Udid::new("A")), Err(SimulatorError::Boot(_))));
        assert_eq!(fake.calls(), ["boot A"]);
    }
}
