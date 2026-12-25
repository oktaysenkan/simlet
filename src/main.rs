mod application;
mod domain;
mod infrastructure;
mod presentation;

use std::sync::Arc;

use application::ports::Ports;
use infrastructure::{
    core_simulator::CoreSimulatorScreens,
    macos::desktop_capture_files::DesktopCaptureFiles,
    xcode::{simctl_recorder::SimctlRecorder, xcode_simulators::XcodeSimulators},
};
use presentation::app::{self, Options};

fn main() {
    let ports = Ports {
        simulators: Arc::new(XcodeSimulators),
        screens: Arc::new(CoreSimulatorScreens),
        recorder: Arc::new(SimctlRecorder),
        capture_files: Arc::new(DesktopCaptureFiles),
    };
    app::run(Options::parse(std::env::args().skip(1)), ports);
}
