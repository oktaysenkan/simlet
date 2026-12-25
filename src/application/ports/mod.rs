pub mod capture_files;
pub mod recorder;
pub mod screen;
pub mod simulators;

use std::sync::Arc;

/// What the app needs from the outside, chosen once in `main`.
#[derive(Clone)]
pub struct Ports {
    pub simulators: Arc<dyn simulators::Simulators>,
    pub screens: Arc<dyn screen::Screens>,
    pub recorder: Arc<dyn recorder::Recorder>,
    pub capture_files: Arc<dyn capture_files::CaptureFiles>,
}
