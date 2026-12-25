use std::time::Instant;

use futures::channel::mpsc::UnboundedReceiver;
use objc2_core_foundation::CFRetained;
use objc2_core_video::CVPixelBuffer;

use crate::domain::{
    errors::SimulatorError,
    touch::Touch,
    value_objects::{rotation::Rotation, udid::Udid},
};

/// One picture of a simulator's screen, the right way up.
#[derive(Clone)]
pub struct Frame {
    /// Stays on the GPU from the simulator to the window, so nothing between them reads it.
    pub image: CFRetained<CVPixelBuffer>,
    pub changed_at: Instant,
    pub rotation: Rotation,
}

// A finished pixel buffer is read-only and its retain count is atomic.
#[allow(unsafe_code)]
unsafe impl Send for Frame {}

/// The screen of a running simulator. Dropping it ends the connection.
pub trait Screen: Send {
    /// The newest frame, unless it was taken already.
    fn take_frame(&self) -> Option<Frame>;

    fn accepts_input(&self) -> bool;

    fn touch(&self, touch: Touch);

    /// `usage` is a USB HID keyboard usage.
    fn key(&self, usage: u64, down: bool);

    fn press_home(&self);
}

pub struct Connection {
    pub screen: Box<dyn Screen>,
    /// Wakes when a frame is ready to take.
    pub woken: UnboundedReceiver<()>,
}

pub trait Screens: Send + Sync {
    fn connect(&self, udid: &Udid) -> Result<Connection, SimulatorError>;
}
