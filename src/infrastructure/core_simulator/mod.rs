//! The screen and input of a running simulator, through `native/core_simulator`.

use std::{
    cell::Cell,
    ffi::{CStr, CString, c_char, c_void},
    ptr::NonNull,
    sync::Mutex,
    time::{Duration, Instant},
};

use futures::channel::mpsc::{UnboundedSender, unbounded};
use objc2_core_foundation::CFRetained;
use objc2_core_video::CVPixelBuffer;

use super::xcode::developer_dir;
use crate::{
    application::ports::screen::{Connection, Frame, Screen, Screens},
    domain::{
        errors::SimulatorError,
        touch::{Fingers, Touch, TouchPhase},
        value_objects::{
            rotation::{Edge, Rotation},
            udid::Udid,
        },
    },
};

unsafe extern "C" {
    fn simulator_open(
        developer_dir: *const c_char,
        udid: *const c_char,
        callback: extern "C" fn(*mut c_void, *mut CVPixelBuffer, u64, u32),
        context: *mut c_void,
        error: *mut c_char,
        error_size: usize,
    ) -> *mut c_void;
    fn simulator_close(handle: *mut c_void);
    fn simulator_has_input(handle: *mut c_void) -> bool;
    fn simulator_touch(handle: *mut c_void, phase: u64, x: f64, y: f64, edge: u64);
    fn simulator_touch_two(handle: *mut c_void, phase: u64, x1: f64, y1: f64, x2: f64, y2: f64);
    fn simulator_key(handle: *mut c_void, usage: u64, down: bool);
    fn simulator_button(handle: *mut c_void, page: u64, usage: u64, down: bool);
    fn simulator_ms_since(then: u64) -> f64;
}

pub struct CoreSimulatorScreens;

impl Screens for CoreSimulatorScreens {
    fn connect(&self, udid: &Udid) -> Result<Connection, SimulatorError> {
        let developer_dir = CString::new(developer_dir().map_err(SimulatorError::Connect)?).unwrap_or_default();
        let udid = CString::new(udid.as_str()).unwrap_or_default();
        let (wake, woken) = unbounded();
        let inbox = Box::into_raw(Box::new(Inbox { latest: Mutex::new(None), wake }));
        let mut error = [0 as c_char; 512];
        let handle = unsafe {
            simulator_open(developer_dir.as_ptr(), udid.as_ptr(), receive, inbox.cast(), error.as_mut_ptr(), error.len())
        };
        if handle.is_null() {
            drop(unsafe { Box::from_raw(inbox) });
            let cause = unsafe { CStr::from_ptr(error.as_ptr()) }.to_string_lossy().into_owned();
            return Err(SimulatorError::Connect(cause));
        }
        Ok(Connection { screen: Box::new(CoreSimulatorScreen { handle, inbox, rotation: Cell::default() }), woken })
    }
}

struct Inbox {
    latest: Mutex<Option<Frame>>,
    wake: UnboundedSender<()>,
}

extern "C" fn receive(context: *mut c_void, image: *mut CVPixelBuffer, changed_at: u64, turns: u32) {
    let inbox = unsafe { &*(context as *const Inbox) };
    let Some(image) = NonNull::new(image) else { return };
    let age = Duration::from_secs_f64(unsafe { simulator_ms_since(changed_at) } / 1000.);
    let frame = Frame {
        image: unsafe { CFRetained::from_raw(image) },
        changed_at: Instant::now() - age,
        rotation: Rotation::from_quarter_turns(turns),
    };
    let unread = inbox.latest.lock().unwrap().replace(frame);
    if unread.is_none() {
        let _ = inbox.wake.unbounded_send(());
    }
}

struct CoreSimulatorScreen {
    handle: *mut c_void,
    inbox: *mut Inbox,
    rotation: Cell<Rotation>,
}

// The native side is not tied to a thread, and only one at a time has the screen.
unsafe impl Send for CoreSimulatorScreen {}

impl Screen for CoreSimulatorScreen {
    fn take_frame(&self) -> Option<Frame> {
        let frame = unsafe { &*self.inbox }.latest.lock().unwrap().take();
        if let Some(frame) = &frame {
            self.rotation.set(frame.rotation);
        }
        frame
    }

    fn accepts_input(&self) -> bool {
        unsafe { simulator_has_input(self.handle) }
    }

    fn touch(&self, touch: Touch) {
        let rotation = self.rotation.get();
        let phase = match touch.phase {
            TouchPhase::Start => 0,
            TouchPhase::Move => 1,
            TouchPhase::End => 2,
        };
        match touch.fingers {
            Fingers::One { at, from_bottom_edge } => {
                let at = rotation.on_panel(at);
                let edge = if from_bottom_edge { edge_number(rotation.bottom_edge()) } else { 0 };
                unsafe { simulator_touch(self.handle, phase, at.x, at.y, edge) }
            }
            Fingers::Two(one, two) => {
                let (one, two) = (rotation.on_panel(one), rotation.on_panel(two));
                unsafe { simulator_touch_two(self.handle, phase, one.x, one.y, two.x, two.y) }
            }
        }
    }

    fn key(&self, usage: u64, down: bool) {
        unsafe { simulator_key(self.handle, usage, down) }
    }

    fn press_home(&self) {
        const CONSUMER: u64 = 0x0c;
        const MENU: u64 = 0x40;
        unsafe {
            simulator_button(self.handle, CONSUMER, MENU, true);
            simulator_button(self.handle, CONSUMER, MENU, false);
        }
    }
}

impl Drop for CoreSimulatorScreen {
    fn drop(&mut self) {
        unsafe {
            simulator_close(self.handle);
            drop(Box::from_raw(self.inbox));
        }
    }
}

fn edge_number(edge: Edge) -> u64 {
    match edge {
        Edge::Top => 1,
        Edge::Left => 2,
        Edge::Bottom => 3,
        Edge::Right => 4,
    }
}
