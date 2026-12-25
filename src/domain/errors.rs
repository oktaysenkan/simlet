use std::fmt;

/// Why something asked of a simulator did not happen. Each holds the cause as the tool gave it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SimulatorError {
    List(String),
    Boot(String),
    Connect(String),
    Orientation(String),
    Screenshot(String),
    Recording(String),
}

impl fmt::Display for SimulatorError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::List(cause) | Self::Boot(cause) | Self::Connect(cause) => f.write_str(cause),
            Self::Orientation(cause) => write!(f, "Couldn't rotate: {cause}"),
            Self::Screenshot(cause) => write!(f, "Couldn't save the screenshot: {cause}"),
            Self::Recording(cause) => write!(f, "Couldn't record: {cause}"),
        }
    }
}

impl std::error::Error for SimulatorError {}
