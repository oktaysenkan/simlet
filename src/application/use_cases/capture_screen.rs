use crate::{
    application::ports::{Ports, recorder::Recording},
    domain::{device::Device, errors::SimulatorError},
};

pub fn take_screenshot(ports: &Ports, device: &Device) -> Result<(), SimulatorError> {
    let file = ports.capture_files.new_file(&device.name, "png");
    ports.simulators.save_screenshot(&device.udid, &file)
}

pub fn start_recording(ports: &Ports, device: &Device) -> Result<Box<dyn Recording>, SimulatorError> {
    let file = ports.capture_files.new_file(&device.name, "mov");
    ports.recorder.start(&device.udid, file)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{application::use_cases::fakes::Fake, domain::value_objects::udid::Udid};

    #[test]
    fn captures_are_named_after_the_simulator() {
        let fake = Fake::default();
        let device = Device { udid: Udid::new("A"), name: "iPhone".into(), runtime: String::new(), booted: true };
        take_screenshot(&fake.ports(), &device).unwrap();
        start_recording(&fake.ports(), &device).unwrap().finish().unwrap();
        assert_eq!(fake.calls(), ["screenshot A iPhone.png", "record A iPhone.mov", "finish"]);
    }
}
