//! iOS device facts via `UIDevice`.
//!
//! Adapted from `gpui-mobile` (Apache-2.0). `sdk_version` stays `None` (the OS
//! version is the API surface); `is_physical_device` comes from the simulator
//! marker ([`is_simulator`]). `model` is the internal identifier
//! (`"iPhone15,2"`), not a marketing name needing an unmaintained lookup table.

use super::DeviceInfo;
use objc2::runtime::AnyObject;
use objc2::{class, msg_send};

/// Copies the `NSString` behind `UTF8String` into a Rust `String`.
///
/// # Safety
/// `object` must be a live Objective-C object responding to `UTF8String` with
/// an `NSString`-compatible result (callers pass `UIDevice`/`NSLocale` props).
unsafe fn utf8_string(object: *mut AnyObject) -> String {
    if object.is_null() {
        return String::new();
    }
    // Edition 2024 requires the unsafe operation to be written out even inside
    // an `unsafe fn`; the message send and the C-string read are both covered
    // by this function's own safety contract.
    unsafe {
        let cstr: *const std::ffi::c_char = msg_send![object, UTF8String];
        if cstr.is_null() {
            return String::new();
        }
        std::ffi::CStr::from_ptr(cstr)
            .to_string_lossy()
            .into_owned()
    }
}

pub fn device_info() -> DeviceInfo {
    unsafe {
        let device: *mut AnyObject = msg_send![class!(UIDevice), currentDevice];
        if device.is_null() {
            return DeviceInfo::default();
        }
        // Each property is read with its own literal selector: `msg_send!`
        // resolves the selector at compile time, so a runtime string dispatch
        // is not available and would be the wrong shape anyway.
        DeviceInfo {
            model: utf8_string(msg_send![device, model]),
            manufacturer: "Apple".to_string(),
            os_name: utf8_string(msg_send![device, systemName]),
            os_version: utf8_string(msg_send![device, systemVersion]),
            sdk_version: None,
            is_physical_device: !is_simulator(),
            locale: locale(),
        }
    }
}

pub fn device_name() -> String {
    unsafe {
        let device: *mut AnyObject = msg_send![class!(UIDevice), currentDevice];
        if device.is_null() {
            return String::new();
        }
        // `UIDevice.name` is the user-visible name ("Humphrey's iPhone"), which
        // is what this function documents — unlike `model`, the internal
        // identifier.
        utf8_string(msg_send![device, name])
    }
}

/// Whether this process runs in the simulator.
///
/// The simulator exports `SIMULATOR_DEVICE_NAME` into the process environment
/// and a device does not, which makes the environment the documented signal. It
/// is read through `std::env` rather than `NSProcessInfo.environment` because
/// the two are the same dictionary and `std::env` needs no framework call — and
/// because a `TARGET_OS_SIMULATOR` compile-time check would answer the wrong
/// question for a universal binary that ships both slices.
fn is_simulator() -> bool {
    std::env::var_os("SIMULATOR_DEVICE_NAME").is_some()
}

/// The current locale as a BCP-47 tag, via `NSLocale.preferredLanguages`.
///
/// The first entry is the user's primary language and is already a BCP-47 tag
/// (`en-US`), so no conversion is needed — unlike `Locale.current.identifier`,
/// which uses `_`.
fn locale() -> String {
    unsafe {
        let languages: *mut AnyObject = msg_send![class!(NSLocale), preferredLanguages];
        if languages.is_null() {
            return String::new();
        }
        let first: *mut AnyObject = msg_send![languages, firstObject];
        utf8_string(first)
    }
}
