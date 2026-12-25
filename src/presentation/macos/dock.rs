//! Sits over an area of another app's window, told what to do by JSON lines on stdin.
//!
//! In:  {"device": udid}  {"area": [right, bottom, width, height]}  {"visible": bool}  {"home": true}
//! Out: {"live": udid}  {"error": message}

use std::{
    ffi::{CString, c_char, c_void},
    io::BufRead,
};

use futures::channel::mpsc::{UnboundedReceiver, unbounded};
use gpui_kit::Window;
use serde_json::Value;

use super::ns_view;

unsafe extern "C" {
    fn dock_start(view: *mut c_void, bundle_id: *const c_char);
    fn dock_set_area(right: f64, bottom: f64, width: f64, height: f64);
    fn dock_set_aspect(aspect: f64);
    fn dock_set_visible(visible: bool);
}

/// One line from the host. It may ask for several things.
#[derive(Debug, Default, PartialEq)]
pub struct Request {
    pub device: Option<String>,
    pub area: Option<Area>,
    pub visible: Option<bool>,
    pub home: bool,
}

/// Measured from the bottom right of the host's window.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Area {
    right: f64,
    bottom: f64,
    width: f64,
    height: f64,
}

impl Request {
    fn parse(line: &str) -> Option<Self> {
        let message: Value = serde_json::from_str(line).ok()?;
        let area = message["area"].as_array().and_then(|numbers| match numbers.as_slice() {
            [right, bottom, width, height] => {
                Some(Area { right: right.as_f64()?, bottom: bottom.as_f64()?, width: width.as_f64()?, height: height.as_f64()? })
            }
            _ => None,
        });
        Some(Self {
            device: message["device"].as_str().map(String::from),
            area,
            visible: message["visible"].as_bool(),
            home: message["home"] == true,
        })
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
            if let Some(request) = Request::parse(&line) {
                let _ = requests.unbounded_send(request);
            }
        }
    });
    received
}

pub fn set_area(Area { right, bottom, width, height }: Area) {
    unsafe { dock_set_area(right, bottom, width, height) }
}

pub fn set_aspect(aspect: f32) {
    unsafe { dock_set_aspect(aspect.into()) }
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

    #[test]
    fn requests_are_read_from_json_lines() {
        let area = Area { right: 20., bottom: 21., width: 353., height: 1023. };
        assert_eq!(Request::parse(r#"{"area":[20,21,353,1023]}"#), Some(Request { area: Some(area), ..Request::default() }));
        assert_eq!(Request::parse(r#"{"device":"A"}"#), Some(Request { device: Some("A".into()), ..Request::default() }));
        assert_eq!(Request::parse(r#"{"visible":false}"#), Some(Request { visible: Some(false), ..Request::default() }));
        assert_eq!(Request::parse(r#"{"home":true}"#), Some(Request { home: true, ..Request::default() }));
        assert_eq!(Request::parse("not json"), None);
    }
}
