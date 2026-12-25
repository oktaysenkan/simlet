use crate::{
    application::ports::Ports,
    domain::{device::Device, errors::SimulatorError, value_objects::rotation::Rotation},
};

/// Turns the simulator on from how it is shown now.
pub fn rotate_simulator(ports: &Ports, device: &Device, shown: Rotation) -> Result<(), SimulatorError> {
    ports.simulators.set_orientation(&device.udid, device.next_orientation(shown))
}
