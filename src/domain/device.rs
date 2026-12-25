use super::value_objects::{orientation::Orientation, rotation::Rotation, udid::Udid};

/// A simulator that Xcode knows.
#[derive(Clone, Debug, PartialEq)]
pub struct Device {
    pub udid: Udid,
    pub name: String,
    pub runtime: String,
    pub booted: bool,
}

impl Device {
    /// The next orientation when turning counterclockwise. iPhones have no upside down
    /// interface, so they go back and forth.
    pub fn next_orientation(&self, shown: Rotation) -> Orientation {
        let is_ipad = self.name.starts_with("iPad");
        match shown {
            Rotation::Upright => Orientation::LandscapeLeft,
            Rotation::CounterClockwise if is_ipad => Orientation::PortraitUpsideDown,
            Rotation::UpsideDown => Orientation::LandscapeRight,
            Rotation::CounterClockwise | Rotation::Clockwise => Orientation::Portrait,
        }
    }
}

/// Running devices first, then by name.
pub fn sort(devices: &mut [Device]) {
    devices.sort_by(|a, b| b.booted.cmp(&a.booted).then_with(|| a.name.cmp(&b.name)));
}

/// The device named by `wanted`, a name or UDID; without it, the first that is running.
pub fn first_to_show<'a>(devices: &'a [Device], wanted: Option<&str>) -> Option<&'a Device> {
    match wanted {
        Some(wanted) => devices.iter().find(|device| device.udid.as_str() == wanted || device.name == wanted),
        None => devices.iter().find(|device| device.booted),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn device(name: &str, booted: bool) -> Device {
        Device { udid: Udid::new(format!("{name}-id")), name: name.into(), runtime: "iOS 27.2".into(), booted }
    }

    #[test]
    fn running_devices_come_first() {
        let mut devices = [device("B", false), device("C", true), device("A", false)];
        sort(&mut devices);
        assert_eq!(devices.map(|device| device.name), ["C", "A", "B"]);
    }

    #[test]
    fn the_wanted_device_is_found_by_name_or_udid() {
        let devices = [device("A", true), device("B", false)];
        assert_eq!(first_to_show(&devices, Some("B")), Some(&devices[1]));
        assert_eq!(first_to_show(&devices, Some("B-id")), Some(&devices[1]));
        assert_eq!(first_to_show(&devices, Some("none")), None);
        assert_eq!(first_to_show(&devices, None), Some(&devices[0]));
    }

    #[test]
    fn only_ipads_turn_upside_down() {
        assert_eq!(device("iPad (A16)", true).next_orientation(Rotation::CounterClockwise), Orientation::PortraitUpsideDown);
        assert_eq!(device("iPhone 17", true).next_orientation(Rotation::CounterClockwise), Orientation::Portrait);
    }
}
