//! Apple preferences via `[[NSUserDefaults alloc] initWithSuiteName:store]`.
//!
//! One arm serves iOS and macOS. `setObject:forKey:` updates the suite's cache
//! synchronously; the system owns the plist flush, so `Ok` means stored as the
//! OS stores it.

use objc2::runtime::AnyObject;
use objc2::{class, msg_send};
use std::ffi::c_char;

#[link(name = "Foundation", kind = "framework")]
unsafe extern "C" {}

pub fn get(store: &str, key: &str) -> Option<String> {
    // The Result-to-Option bridge is deliberate: a failed reach is not the
    // key's absence, and a caller asking for a value must not mistake one
    // for the other — the `ok()?` turns "could not even ask" into `None`
    // only at this boundary, where the API has no room for the reason.
    let defaults = unsafe { suite(store) }.ok()?;
    let key = unsafe { ns_string(key) }.ok()?;
    unsafe {
        let value: *mut AnyObject = msg_send![defaults, stringForKey: key];
        string_from_nsstring(value)
    }
}

pub fn set(store: &str, key: &str, value: &str) -> Result<(), String> {
    unsafe {
        let defaults = suite(store)?;
        let key = ns_string(key)?;
        let value = ns_string(value)?;
        let _: () = msg_send![defaults, setObject: value, forKey: key];
        Ok(())
    }
}

pub fn remove(store: &str, key: &str) -> Result<(), String> {
    unsafe {
        let defaults = suite(store)?;
        let key = ns_string(key)?;
        let _: () = msg_send![defaults, removeObjectForKey: key];
        Ok(())
    }
}

/// Remove a whole suite from the persistent store, best-effort (tests only).
///
/// `removePersistentDomainForName:` is an instance method; also unlinks the
/// lingering plist best-effort so a test store leaves no domain behind.
#[cfg(test)]
pub fn remove_domain(store: &str) {
    unsafe {
        let Ok(defaults) = suite(store) else {
            return;
        };
        let Ok(name) = ns_string(store) else {
            return;
        };
        let _: () = msg_send![defaults, removePersistentDomainForName: name];
    }
    if let Some(home) = std::env::var_os("HOME") {
        let plist = std::path::Path::new(&home)
            .join("Library/Preferences")
            .join(format!("{store}.plist"));
        let _ = std::fs::remove_file(plist);
    }
}

/// `[[NSUserDefaults alloc] initWithSuiteName:]`.
unsafe fn suite(store: &str) -> Result<*mut AnyObject, String> {
    let name = unsafe { ns_string(store) }?;
    let defaults: *mut AnyObject = msg_send![class!(NSUserDefaults), alloc];
    if defaults.is_null() {
        return Err("prefs: NSUserDefaults alloc returned null".into());
    }
    let suite: *mut AnyObject = msg_send![defaults, initWithSuiteName: name];
    if suite.is_null() {
        Err("prefs: initWithSuiteName returned null".into())
    } else {
        Ok(suite)
    }
}

/// An `NSString` object as a Rust string, with null meaning absent.
///
/// `nil` and `@""` are different answers, and the OS reports both: `nil` from
/// `stringForKey:` means the key is absent, while `@""` means the key is
/// present and holds an empty string. Collapsing the two into `None` made this
/// arm disagree with the Android and file arms, which return `Some("")`, so a
/// caller could not tell "unset" from "set to empty" on Apple alone.
unsafe fn string_from_nsstring(value: *mut AnyObject) -> Option<String> {
    if value.is_null() {
        return None;
    }
    let cstr: *const c_char = unsafe { msg_send![value, UTF8String] };
    if cstr.is_null() {
        return None;
    }
    Some(
        unsafe { std::ffi::CStr::from_ptr(cstr) }
            .to_string_lossy()
            .into_owned(),
    )
}

/// `+[NSString stringWithUTF8String:]`.
unsafe fn ns_string(value: &str) -> Result<*mut AnyObject, String> {
    let c = std::ffi::CString::new(value)
        .map_err(|_| format!("prefs: the string contains a NUL byte: {value:?}"))?;
    let string: *mut AnyObject = msg_send![class!(NSString), stringWithUTF8String: c.as_ptr()];
    if string.is_null() {
        return Err("prefs: could not create an NSString".into());
    }
    Ok(string)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Real `NSUserDefaults` roundtrip on a suite named for this test.
    ///
    /// Suite name carries pid, nanosecond stamp and an atomic counter so a late
    /// cleanup from another run cannot interfere.
    #[test]
    fn apple_roundtrip_through_the_real_store() {
        // The shared helper, not a local copy of its format: a second
        // hand-rolled `pid + nanos` name collided with the other test's and
        // made one cleanup erase the other's live domain.
        let suite_name = crate::tests::unique_store_name();

        set(&suite_name, "greeting", "hello = with\todd\ncharacters").unwrap();
        assert_eq!(
            get(&suite_name, "greeting").as_deref(),
            Some("hello = with\todd\ncharacters")
        );
        set(&suite_name, "second", "2").unwrap();
        remove(&suite_name, "greeting").unwrap();
        assert_eq!(get(&suite_name, "greeting"), None);
        assert_eq!(get(&suite_name, "second").as_deref(), Some("2"));

        // An empty string is a value, not an absence — the OS distinguishes
        // them, and the Android and file arms already report `Some("")`.
        set(&suite_name, "empty", "").unwrap();
        assert_eq!(get(&suite_name, "empty").as_deref(), Some(""));
        assert_eq!(get(&suite_name, "never-set"), None);

        // Leave no plist behind — the same helper `lib.rs`'s test cleanup
        // uses, so the cleanup path has one definition and the test exercises
        // it.
        remove_domain(&suite_name);
    }
}
