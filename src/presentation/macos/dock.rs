//! Sits over an area of another app's window, told what to do by JSON lines on stdin.
//!
//! In:  {"device": udid}  {"area": [right, bottom, width, height]}  {"centered": bool}  {"visible": bool}  {"home": true}
//! Out: {"live": udid}  {"error": message}

use std::{
    ffi::{CString, c_char, c_void},
    io::BufRead,
};

use futures::channel::mpsc::{UnboundedReceiver, unbounded};
use gpui_kit::Window;
use serde::Deserialize;

use super::ns_view;

unsafe extern "C" {
    fn dock_start(view: *mut c_void, host: *const c_char);
    fn dock_set_area(right: f64, bottom: f64, width: f64, height: f64);
    fn dock_set_centered(centered: bool);
    fn dock_set_shape(aspect: f64, corner_share: f64);
    fn dock_set_visible(visible: bool);
}

/// One line from the host. It may ask for several things.
#[derive(Debug, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct Request {
    pub device: Option<String>,
    pub area: Option<Area>,
    pub centered: Option<bool>,
    pub visible: Option<bool>,
    pub home: bool,
}

/// Measured from the bottom right of the host's window.
#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
#[serde(from = "[f64; 4]")]
pub struct Area {
    right: f64,
    bottom: f64,
    width: f64,
    height: f64,
}

impl From<[f64; 4]> for Area {
    fn from([right, bottom, width, height]: [f64; 4]) -> Self {
        Self { right, bottom, width, height }
    }
}

/// Docks the window. The receiver ends when the host closes stdin.
pub fn start(host: &str, window: &Window) -> UnboundedReceiver<Request> {
    let (requests, received) = unbounded();
    let host = CString::new(host).unwrap_or_default();
    if let Some(view) = ns_view(window) {
        unsafe { dock_start(view, host.as_ptr()) };
    }
    std::thread::spawn(move || {
        for line in std::io::stdin().lock().lines().map_while(Result::ok) {
            if let Ok(request) = serde_json::from_str(&line) {
                let _ = requests.unbounded_send(request);
            }
        }
    });
    received
}

pub fn set_area(Area { right, bottom, width, height }: Area) {
    unsafe { dock_set_area(right, bottom, width, height) }
}

/// Whether a screen shorter than the area lies in its middle, not at its top.
pub fn set_centered(centered: bool) {
    unsafe { dock_set_centered(centered) }
}

/// `corner_share` is the corners' radius, of the shorter side.
pub fn set_shape(aspect: f32, corner_share: f32) {
    unsafe { dock_set_shape(aspect.into(), corner_share.into()) }
}

pub fn set_visible(visible: bool) {
    unsafe { dock_set_visible(visible) }
}

pub fn report_live(udid: &str) {
    println!("{}", serde_json::json!({ "live": udid }));
}

pub fn report_error(message: &str) {
    println!("{}", serde_json::json!({ "error": message }));
}

#[cfg(test)]
mod tests {
    use super::{Area, Request};

    fn read(line: &str) -> Option<Request> {
        serde_json::from_str(line).ok()
    }

    #[test]
    fn requests_are_read_from_json_lines() {
        let area = Area { right: 20., bottom: 21., width: 353., height: 1023. };
        assert_eq!(read(r#"{"area":[20,21,353,1023]}"#), Some(Request { area: Some(area), ..Request::default() }));
        assert_eq!(read(r#"{"device":"A"}"#), Some(Request { device: Some("A".into()), ..Request::default() }));
        assert_eq!(read(r#"{"centered":true}"#), Some(Request { centered: Some(true), ..Request::default() }));
        assert_eq!(read(r#"{"visible":false}"#), Some(Request { visible: Some(false), ..Request::default() }));
        assert_eq!(read(r#"{"home":true}"#), Some(Request { home: true, ..Request::default() }));
        assert_eq!(read("not json"), None);
    }
}
