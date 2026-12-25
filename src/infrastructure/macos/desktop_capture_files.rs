use std::path::PathBuf;

use jiff::ZonedDateTime;

use crate::application::ports::capture_files::CaptureFiles;

/// Saves to the Desktop, named as macOS names its own screenshots.
pub struct DesktopCaptureFiles;

impl CaptureFiles for DesktopCaptureFiles {
    fn new_file(&self, name: &str, extension: &str) -> PathBuf {
        let taken_at = ZonedDateTime::now().strftime("%Y-%m-%d at %H.%M.%S");
        std::env::home_dir().unwrap_or_default().join("Desktop").join(format!("{name} {taken_at}.{extension}"))
    }
}
