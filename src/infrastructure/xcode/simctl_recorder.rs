use std::{
    path::PathBuf,
    process::{Child, Command, Stdio},
};

use crate::{
    application::ports::recorder::{Recorder, Recording},
    domain::{errors::SimulatorError, value_objects::udid::Udid},
};

const SIGINT: i32 = 2;

unsafe extern "C" {
    fn kill(pid: i32, signal: i32) -> i32;
}

pub struct SimctlRecorder;

impl Recorder for SimctlRecorder {
    fn start(&self, udid: &Udid, file: PathBuf) -> Result<Box<dyn Recording>, SimulatorError> {
        let child = Command::new("xcrun")
            .args(["simctl", "io", udid.as_str(), "recordVideo"])
            .arg(&file)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|error| SimulatorError::Recording(format!("xcrun: {error}")))?;
        Ok(Box::new(SimctlRecording { child: Some(child), file }))
    }
}

struct SimctlRecording {
    /// Gone once finished, so its process id is never signalled again.
    child: Option<Child>,
    file: PathBuf,
}

impl Recording for SimctlRecording {
    fn finish(mut self: Box<Self>) -> Result<(), SimulatorError> {
        let Some(mut child) = self.child.take() else { return Ok(()) };
        interrupt(&child);
        child.wait().map_err(|error| SimulatorError::Recording(error.to_string()))?;
        if self.file.exists() { Ok(()) } else { Err(SimulatorError::Recording("simctl saved no file.".into())) }
    }
}

impl Drop for SimctlRecording {
    fn drop(&mut self) {
        if let Some(child) = &self.child {
            interrupt(child);
        }
    }
}

/// simctl completes the file on this signal; any other leaves it unreadable.
fn interrupt(child: &Child) {
    unsafe { kill(child.id() as i32, SIGINT) };
}
