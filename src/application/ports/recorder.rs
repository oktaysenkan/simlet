use std::path::PathBuf;

use crate::domain::{errors::SimulatorError, value_objects::udid::Udid};

/// A recording in progress. Dropping it stops it too, without waiting for the file.
pub trait Recording: Send {
    /// Returns once the file is complete.
    fn finish(self: Box<Self>) -> Result<(), SimulatorError>;
}

pub trait Recorder: Send + Sync {
    fn start(&self, udid: &Udid, file: PathBuf) -> Result<Box<dyn Recording>, SimulatorError>;
}
