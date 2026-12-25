use std::path::PathBuf;

/// Where screenshots and recordings go.
pub trait CaptureFiles: Send + Sync {
    /// A new file for a capture of the simulator called `name`, taken now.
    fn new_file(&self, name: &str, extension: &str) -> PathBuf;
}
