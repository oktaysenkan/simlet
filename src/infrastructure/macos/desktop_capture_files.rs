use std::{
    ffi::{CStr, c_char},
    path::PathBuf,
};

use crate::application::ports::capture_files::CaptureFiles;

unsafe extern "C" {
    fn desktop_timestamp(out: *mut c_char, size: usize);
}

/// Saves to the Desktop, named as macOS names its own screenshots.
pub struct DesktopCaptureFiles;

impl CaptureFiles for DesktopCaptureFiles {
    fn new_file(&self, name: &str, extension: &str) -> PathBuf {
        let file = format!("{name} {}.{extension}", timestamp());
        std::env::home_dir().unwrap_or_default().join("Desktop").join(file)
    }
}

fn timestamp() -> String {
    let mut out = [0 as c_char; 32];
    unsafe {
        desktop_timestamp(out.as_mut_ptr(), out.len());
        CStr::from_ptr(out.as_ptr()).to_string_lossy().into_owned()
    }
}
