//! iOS and macOS directories via the Foundation C function
//! `NSSearchPathForDirectoriesInDomains` (not an `objc2` message send).
//!
//! Downloads is `None` on both: iOS has no per-app Downloads directory, and
//! macOS's search-path API exposes no per-app subdirectory there — inventing
//! `~/Downloads/<app>` would be policy this crate does not choose.

use super::AppDirectory;
use std::ffi::c_char;
use std::path::PathBuf;

#[link(name = "Foundation", kind = "framework")]
unsafe extern "C" {
    /// `NSSearchPathDirectory` (`NSUInteger`), `NSSearchPathDomainMask`, `BOOL`
    /// (`signed char`, true = 1) → autoreleased `NSArray` of `NSString`,
    /// copied out immediately.
    fn NSSearchPathForDirectoriesInDomains(
        directory: usize,
        domain_mask: usize,
        expand_tilde: bool,
    ) -> *mut AnyObject;
}

use objc2::msg_send;
/// objc2's `AnyObject` keeps the declaration from needing a second runtime
/// crate: the array and the strings are traversed by `UTF8String`, the same
/// trick the other Apple arms use.
use objc2::runtime::AnyObject;

/// `NSSearchPathDirectory` values, from `NSPathUtilities.h`.
const NS_DOCUMENT_DIRECTORY: usize = 9;
const NS_CACHES_DIRECTORY: usize = 13;
const NS_APPLICATION_SUPPORT_DIRECTORY: usize = 14;

/// `NSUserDomainMask` — the per-user domain. The local and network domains
/// are shared volumes an app has no business writing to.
const NS_USER_DOMAIN_MASK: usize = 1;

pub fn app_dir(dir: AppDirectory) -> Option<PathBuf> {
    let directory = match dir {
        AppDirectory::ApplicationSupport => NS_APPLICATION_SUPPORT_DIRECTORY,
        AppDirectory::Documents => NS_DOCUMENT_DIRECTORY,
        AppDirectory::Cache => NS_CACHES_DIRECTORY,
        AppDirectory::Downloads => return None,
    };
    unsafe { search(directory) }
}

unsafe fn search(directory: usize) -> Option<PathBuf> {
    let paths =
        unsafe { NSSearchPathForDirectoriesInDomains(directory, NS_USER_DOMAIN_MASK, true) };
    if paths.is_null() {
        return None;
    }
    // The array's first entry is the domain's answer.
    let first: *mut AnyObject = unsafe { msg_send![paths, firstObject] };
    if first.is_null() {
        return None;
    }
    let cstr: *const c_char = unsafe { msg_send![first, UTF8String] };
    if cstr.is_null() {
        return None;
    }
    let s = unsafe { std::ffi::CStr::from_ptr(cstr) }
        .to_string_lossy()
        .into_owned();
    if s.is_empty() {
        None
    } else {
        Some(PathBuf::from(s))
    }
}
