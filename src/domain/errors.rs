use thiserror::Error;

/// Why something asked of a simulator did not happen. Each holds the cause as the tool gave it.
#[derive(Clone, Debug, PartialEq, Eq, Error)]
pub enum SimulatorError {
    #[error("{0}")]
    List(String),
    #[error("{0}")]
    Boot(String),
    #[error("{0}")]
    Connect(String),
    #[error("Couldn't rotate: {0}")]
    Orientation(String),
    #[error("Couldn't save the screenshot: {0}")]
    Screenshot(String),
    #[error("Couldn't record: {0}")]
    Recording(String),
}
