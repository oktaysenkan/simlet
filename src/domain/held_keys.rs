use std::collections::HashSet;

/// The keys held down in the simulator, by USB HID usage.
#[derive(Default)]
pub struct HeldKeys(HashSet<u64>);

impl HeldKeys {
    /// Whether this changed the key; a repeat does not.
    pub fn set(&mut self, usage: u64, down: bool) -> bool {
        if down { self.0.insert(usage) } else { self.0.remove(&usage) }
    }

    pub fn take_all(&mut self) -> impl Iterator<Item = u64> + use<> {
        std::mem::take(&mut self.0).into_iter()
    }
}
