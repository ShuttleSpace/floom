//! Apple Wi-Fi identity via the SystemConfiguration C API (no objc2).
//!
//! `CNCopySupportedInterfaces` names interfaces; `CNCopyCurrentNetworkInfo`
//! returns a CFDictionary whose `SSID`/`BSSID` keys are found by CFString
//! content equality, avoiding the exported constant symbols. On iOS 13+ NULL
//! means missing `com.apple.developer.network-information` entitlement or no
//! associated network, so both report `Err`. On unsigned macOS the OS redacts
//! SSIDs from API and CLI alike — the platform's correct refusal.

use super::WifiInfo;
use std::ffi::c_char;
use std::ffi::c_void;

/// `kCFStringEncodingUTF8`.
const K_CF_STRING_ENCODING_UTF8: u32 = 0x0800_0100;

#[link(name = "SystemConfiguration", kind = "framework")]
unsafe extern "C" {
    /// `CFArrayRef` of `CFStringRef` interface names.
    fn CNCopySupportedInterfaces() -> *mut c_void;
    /// `CFDictionaryRef` for the named interface, or NULL.
    fn CNCopyCurrentNetworkInfo(interface_name: *const c_void) -> *mut c_void;
}

#[link(name = "CoreFoundation", kind = "framework")]
unsafe extern "C" {
    fn CFArrayGetCount(array: *const c_void) -> isize;
    fn CFArrayGetValueAtIndex(array: *const c_void, idx: isize) -> *const c_void;
    fn CFDictionaryGetValue(dict: *const c_void, key: *const c_void) -> *const c_void;
    fn CFStringCreateWithCString(
        alloc: *const c_void,
        c_str: *const c_char,
        encoding: u32,
    ) -> *const c_void;
    /// Returns `Boolean` — an `unsigned char` in CF's C ABI, not `_Bool`,
    /// hence `u8` here.
    fn CFStringGetCString(
        the_string: *const c_void,
        buffer: *mut c_char,
        buffer_size: isize,
        encoding: u32,
    ) -> u8;
    fn CFRelease(cf: *const c_void);
}

pub fn wifi_info() -> Result<WifiInfo, String> {
    unsafe {
        let interfaces = CNCopySupportedInterfaces();
        if interfaces.is_null() {
            return Err("wifi_info: CNCopySupportedInterfaces returned no array — \
                 the SystemConfiguration Wi-Fi surface is unavailable here"
                .into());
        }
        let count = CFArrayGetCount(interfaces);
        if count == 0 {
            // No interface to ask about: a machine without Wi-Fi hardware,
            // or with it off. An empty answer, not a failure.
            CFRelease(interfaces);
            return Ok(WifiInfo::default());
        }
        let first = CFArrayGetValueAtIndex(interfaces, 0);
        if first.is_null() {
            CFRelease(interfaces);
            return Err("wifi_info: the interface array's first entry is null".into());
        }

        let info = CNCopyCurrentNetworkInfo(first);
        CFRelease(interfaces);
        if info.is_null() {
            return Err(
                "wifi_info: CNCopyCurrentNetworkInfo returned nothing — on iOS 13+ and \
                 recent macOS this is the missing \
                 com.apple.developer.network-information entitlement (SSID is treated as \
                 location, and the call refuses without it) as often as it is \
                 \"not associated with a network\"; the API does not distinguish"
                    .into(),
            );
        }

        let ssid = dict_string(info, b"SSID\0");
        let bssid = dict_string(info, b"BSSID\0");
        CFRelease(info);
        Ok(WifiInfo { ssid, bssid })
    }
}

/// One dictionary value as a Rust string, or `None` when the key is absent
/// or the value is not a string.
unsafe fn dict_string(dict: *const c_void, key: &[u8]) -> Option<String> {
    let key_string = unsafe {
        CFStringCreateWithCString(
            std::ptr::null(),
            key.as_ptr().cast(),
            K_CF_STRING_ENCODING_UTF8,
        )
    };
    if key_string.is_null() {
        return None;
    }
    let value = unsafe { CFDictionaryGetValue(dict, key_string) };
    unsafe { CFRelease(key_string) };
    if value.is_null() {
        return None;
    }
    // SSIDs are at most 32 bytes and BSSIDs 17; 256 leaves room for any
    // UTF-8 expansion a hostile network name might carry.
    let mut buffer = [0u8; 256];
    let ok = unsafe {
        CFStringGetCString(
            value,
            buffer.as_mut_ptr().cast(),
            buffer.len() as isize,
            K_CF_STRING_ENCODING_UTF8,
        )
    };
    if ok == 0 {
        return None;
    }
    let len = buffer.iter().position(|b| *b == 0).unwrap_or(buffer.len());
    let s = String::from_utf8_lossy(&buffer[..len]).into_owned();
    if s.is_empty() { None } else { Some(s) }
}
