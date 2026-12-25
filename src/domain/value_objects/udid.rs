use std::fmt;

/// The id that identifies a simulator to Xcode's tools.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Udid(String);

impl Udid {
    pub fn new(value: impl Into<String>) -> Self {
        Self(value.into())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for Udid {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
