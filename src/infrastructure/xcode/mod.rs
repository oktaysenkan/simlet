//! Xcode's command line tools.

pub mod simctl_recorder;
pub mod xcode_simulators;

use std::process::Command;

pub(super) fn developer_dir() -> Result<String, String> {
    run("xcode-select", &["-p"]).map(|path| path.trim().to_string())
}

fn run(program: &str, args: &[&str]) -> Result<String, String> {
    let output = Command::new(program).args(args).output().map_err(|error| format!("{program}: {error}"))?;
    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).trim().to_string());
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}
