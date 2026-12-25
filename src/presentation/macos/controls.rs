//! The window's glass buttons: GPUI has no glass of its own.

use std::ffi::{CString, c_char, c_void};

use futures::channel::mpsc::{UnboundedReceiver, UnboundedSender, unbounded};
use gpui_kit::Window;
use serde_json::json;

use super::ns_view;

unsafe extern "C" {
    fn controls_start(
        view: *mut c_void,
        left: f64,
        margin: f64,
        middle: f64,
        pressed: extern "C" fn(*mut c_void, i64),
        context: *mut c_void,
    );
    fn controls_update(json: *const c_char);
    fn controls_saved(recording: bool);
    fn controls_picker_left() -> f64;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Control {
    Home,
    Picker,
    Screenshot,
    Record,
    Rotate,
}

impl Control {
    fn from_number(number: i64) -> Option<Self> {
        match number {
            1 => Some(Self::Home),
            2 => Some(Self::Picker),
            3 => Some(Self::Screenshot),
            4 => Some(Self::Record),
            5 => Some(Self::Rotate),
            _ => None,
        }
    }
}

/// Where the controls go: the picker from `left`, all of them `margin` from the window's edges.
pub struct Placement {
    pub left: f32,
    pub margin: f32,
    pub title_bar_middle: f32,
}

extern "C" fn pressed(context: *mut c_void, number: i64) {
    let presses = unsafe { &*context.cast::<UnboundedSender<Control>>() };
    if let Some(control) = Control::from_number(number) {
        let _ = presses.unbounded_send(control);
    }
}

/// Adds the controls to the window. The receiver gets each press.
pub fn start(placement: Placement, window: &Window) -> UnboundedReceiver<Control> {
    let (presses, received) = unbounded::<Control>();
    if let Some(view) = ns_view(window) {
        // The controls live as long as the app does.
        let context = Box::into_raw(Box::new(presses)).cast();
        let Placement { left, margin, title_bar_middle } = placement;
        unsafe { controls_start(view, left.into(), margin.into(), title_bar_middle.into(), pressed, context) };
    }
    received
}

pub fn update(title: &str, live: bool, recording: bool) {
    if let Ok(state) = CString::new(json!({ "title": title, "live": live, "recording": recording }).to_string()) {
        unsafe { controls_update(state.as_ptr()) };
    }
}

pub fn show_screenshot_saved() {
    unsafe { controls_saved(false) }
}

pub fn show_recording_saved() {
    unsafe { controls_saved(true) }
}

pub fn picker_left() -> f32 {
    unsafe { controls_picker_left() as f32 }
}
