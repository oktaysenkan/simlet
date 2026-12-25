use std::{
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
};

use futures::channel::mpsc::unbounded;

use crate::{
    application::ports::{
        Ports,
        capture_files::CaptureFiles,
        recorder::{Recorder, Recording},
        screen::{Connection, Frame, Screen, Screens},
        simulators::Simulators,
    },
    domain::{
        device::Device,
        errors::SimulatorError,
        touch::Touch,
        value_objects::{orientation::Orientation, udid::Udid},
    },
};

/// Every port at once. Writes down what it is asked.
#[derive(Clone, Default)]
pub struct Fake {
    calls: Arc<Mutex<Vec<String>>>,
    boot_fails: bool,
}

impl Fake {
    pub fn failing_to_boot() -> Self {
        Self { boot_fails: true, ..Self::default() }
    }

    pub fn ports(&self) -> Ports {
        let fake = Arc::new(self.clone());
        Ports { simulators: fake.clone(), screens: fake.clone(), recorder: fake.clone(), capture_files: fake }
    }

    pub fn calls(&self) -> Vec<String> {
        self.calls.lock().unwrap().clone()
    }

    fn note(&self, call: String) {
        self.calls.lock().unwrap().push(call);
    }
}

impl Simulators for Fake {
    fn list(&self) -> Result<Vec<Device>, SimulatorError> {
        Ok(Vec::new())
    }

    fn boot(&self, udid: &Udid) -> Result<(), SimulatorError> {
        self.note(format!("boot {udid}"));
        if self.boot_fails { Err(SimulatorError::Boot("no".into())) } else { Ok(()) }
    }

    fn set_orientation(&self, udid: &Udid, orientation: Orientation) -> Result<(), SimulatorError> {
        self.note(format!("orient {udid} {orientation:?}"));
        Ok(())
    }

    fn save_screenshot(&self, udid: &Udid, file: &Path) -> Result<(), SimulatorError> {
        self.note(format!("screenshot {udid} {}", file.display()));
        Ok(())
    }
}

impl Screens for Fake {
    fn connect(&self, udid: &Udid) -> Result<Connection, SimulatorError> {
        self.note(format!("connect {udid}"));
        Ok(Connection { screen: Box::new(self.clone()), woken: unbounded().1 })
    }
}

impl Screen for Fake {
    fn take_frame(&self) -> Option<Frame> {
        None
    }
    fn accepts_input(&self) -> bool {
        true
    }
    fn touch(&self, _: Touch) {}
    fn key(&self, _: u64, _: bool) {}
    fn press_home(&self) {}
}

impl Recorder for Fake {
    fn start(&self, udid: &Udid, file: PathBuf) -> Result<Box<dyn Recording>, SimulatorError> {
        self.note(format!("record {udid} {}", file.display()));
        Ok(Box::new(self.clone()))
    }
}

impl Recording for Fake {
    fn finish(self: Box<Self>) -> Result<(), SimulatorError> {
        self.note("finish".into());
        Ok(())
    }
}

impl CaptureFiles for Fake {
    fn new_file(&self, name: &str, extension: &str) -> PathBuf {
        format!("{name}.{extension}").into()
    }
}
