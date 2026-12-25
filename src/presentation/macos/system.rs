use keycode::{KeyMap, KeyMapping};

unsafe extern "C" {
    fn system_current_key_code() -> i32;
    fn system_reduced_motion() -> bool;
}

pub fn reduced_motion() -> bool {
    unsafe { system_reduced_motion() }
}

/// The USB HID usage of the key whose event is being handled.
pub fn current_key_usage() -> Option<u64> {
    let code = u16::try_from(unsafe { system_current_key_code() }).ok()?;
    KeyMap::try_from(KeyMapping::Mac(code)).ok().map(|key| key.usb.into())
}
