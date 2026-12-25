use std::{collections::BTreeMap, path::Path};

use serde::Deserialize;

use super::run;
use crate::{
    application::ports::simulators::Simulators,
    domain::{
        device::Device,
        errors::SimulatorError,
        value_objects::{orientation::Orientation, udid::Udid},
    },
};

pub struct XcodeSimulators;

impl Simulators for XcodeSimulators {
    fn list(&self) -> Result<Vec<Device>, SimulatorError> {
        let listed = run("xcrun", &["simctl", "list", "devices", "available", "-j"]).map_err(SimulatorError::List)?;
        read_devices(&listed)
    }

    fn boot(&self, udid: &Udid) -> Result<(), SimulatorError> {
        run("xcrun", &["simctl", "bootstatus", udid.as_str(), "-b"]).map(drop).map_err(SimulatorError::Boot)
    }

    fn set_orientation(&self, udid: &Udid, orientation: Orientation) -> Result<(), SimulatorError> {
        let orientation = match orientation {
            Orientation::Portrait => "portrait",
            Orientation::PortraitUpsideDown => "portraitUpsideDown",
            Orientation::LandscapeLeft => "landscapeLeft",
            Orientation::LandscapeRight => "landscapeRight",
        };
        run("xcrun", &["devicectl", "device", "orientation", "set", "--device", udid.as_str(), orientation])
            .map(drop)
            .map_err(SimulatorError::Orientation)
    }

    fn save_screenshot(&self, udid: &Udid, file: &Path) -> Result<(), SimulatorError> {
        run("xcrun", &["simctl", "io", udid.as_str(), "screenshot", &file.to_string_lossy()])
            .map(drop)
            .map_err(SimulatorError::Screenshot)
    }
}

#[derive(Deserialize)]
struct Listed {
    devices: BTreeMap<String, Vec<ListedDevice>>,
}

#[derive(Deserialize)]
struct ListedDevice {
    udid: String,
    name: String,
    state: String,
}

fn read_devices(json: &str) -> Result<Vec<Device>, SimulatorError> {
    let listed: Listed = serde_json::from_str(json).map_err(|error| SimulatorError::List(error.to_string()))?;
    let devices = listed.devices.into_iter().flat_map(|(runtime, devices)| {
        let runtime = runtime_name(&runtime);
        devices.into_iter().map(move |device| Device {
            udid: Udid::new(device.udid),
            name: device.name,
            runtime: runtime.clone(),
            booted: device.state == "Booted",
        })
    });
    Ok(devices.collect())
}

/// "com.apple.CoreSimulator.SimRuntime.iOS-27-2" is "iOS 27.2".
fn runtime_name(id: &str) -> String {
    id.rsplit('.').next().unwrap_or_default().replacen('-', " ", 1).replace('-', ".")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn devices_are_read_from_simctl() {
        let json =
            r#"{"devices":{"com.apple.CoreSimulator.SimRuntime.iOS-27-2":[{"udid":"A","name":"iPhone 17","state":"Booted"}]}}"#;
        let expected = Device { udid: Udid::new("A"), name: "iPhone 17".into(), runtime: "iOS 27.2".into(), booted: true };
        assert_eq!(read_devices(json), Ok(vec![expected]));
    }
}
