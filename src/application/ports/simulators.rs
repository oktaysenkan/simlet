use std::path::Path;

use crate::domain::{
    device::Device,
    errors::SimulatorError,
    value_objects::{orientation::Orientation, udid::Udid},
};

/// The simulators of this Mac.
pub trait Simulators: Send + Sync {
    /// In no particular order.
    fn list(&self) -> Result<Vec<Device>, SimulatorError>;

    /// Returns once the simulator has started, at once when it is running already.
    fn boot(&self, udid: &Udid) -> Result<(), SimulatorError>;

    fn set_orientation(&self, udid: &Udid, orientation: Orientation) -> Result<(), SimulatorError>;

    fn save_screenshot(&self, udid: &Udid, file: &Path) -> Result<(), SimulatorError>;
}
