//! How an Android app learns the address a driver should reach it on.
//!
//! `std::env::var` is useless here: the shell forks the process, so the only
//! environment a driven app has is what `am start` was given, and setting that
//! per launch is not something a driver can do. The Android way to hand a debug
//! flag to a running app is a system property, which needs no permission to
//! read and is visible in `getprop` when a run is being reconstructed later.
//!
//! The property is checked only when `FLOOM_DRIVE` is absent, so a host that
//! can set the environment (a test harness, a desktop build) keeps it.

/// The property a driver sets to reach an app: `debug.floom.drive=127.0.0.1:7912`.
pub const DRIVE_PROPERTY: &str = "debug.floom.drive";

/// Reads `debug.floom.drive`, or nothing when it is unset or blank.
pub fn drive_property() -> Option<String> {
    let name = std::ffi::CString::new(DRIVE_PROPERTY).ok()?;
    let mut value = [0u8; 92];
    // SAFETY: `__system_property_get` is part of bionic's stable exported ABI,
    // and it writes at most `PROP_VALUE_MAX` (92) bytes plus a terminator into
    // the buffer it is given, which is exactly this buffer's size.
    let len = unsafe {
        __system_property_get(name.as_ptr(), value.as_mut_ptr().cast::<std::ffi::c_char>())
    };
    if len <= 0 {
        return None;
    }
    let text = std::str::from_utf8(&value[..len as usize]).ok()?.trim();
    (!text.is_empty()).then(|| text.to_string())
}

unsafe extern "C" {
    fn __system_property_get(name: *const std::ffi::c_char, value: *mut std::ffi::c_char) -> i32;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_property_name_is_the_documented_one() {
        assert_eq!(DRIVE_PROPERTY, "debug.floom.drive");
    }
}
