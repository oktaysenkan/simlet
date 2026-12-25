use crate::{
    application::ports::Ports,
    domain::{
        device::{self, Device},
        errors::SimulatorError,
    },
};

pub fn list_devices(ports: &Ports) -> Result<Vec<Device>, SimulatorError> {
    let mut devices = ports.simulators.list()?;
    device::sort(&mut devices);
    Ok(devices)
}
