//! iOS sensor availability via `CoreMotion` and `UIDevice`.
//!
//! Adapted from `gpui-mobile` (Apache-2.0). `CMMotionManager` answers
//! accelerometer/gyro/magnetometer, `CMAltimeter` the barometer. Proximity is
//! `false` (enabling monitoring is a side effect, not a query) and ambient
//! light is `false` (no third-party API); four real kinds distinguish this from
//! a broken bridge. Four stable `msg_send!` selectors replace `objc2-core-motion`.

use super::SensorKind;
use objc2::runtime::AnyObject;
use objc2::{class, msg_send};

// `class!(CMMotionManager)` resolves through `objc_getClass`, which only finds
// the class if the framework is loaded — so the plugin links CoreMotion even
// though it calls no C function from it.
#[link(name = "CoreMotion", kind = "framework")]
unsafe extern "C" {}

pub fn available_sensors() -> Vec<SensorKind> {
    SensorKind::all()
        .iter()
        .copied()
        .filter(|kind| is_sensor_available(*kind))
        .collect()
}

pub fn is_sensor_available(kind: SensorKind) -> bool {
    match kind {
        SensorKind::Accelerometer => unsafe {
            let available: bool = msg_send![motion_manager(), accelerometerAvailable];
            available
        },
        SensorKind::Gyroscope => unsafe {
            let available: bool = msg_send![motion_manager(), gyroAvailable];
            available
        },
        SensorKind::Magnetometer => unsafe {
            let available: bool = msg_send![motion_manager(), magnetometerAvailable];
            available
        },
        SensorKind::Barometer => unsafe {
            let available: bool = msg_send![class!(CMAltimeter), isRelativeAltitudeAvailable];
            available
        },
        // See the module note: neither has a query that answers this question.
        SensorKind::Proximity | SensorKind::AmbientLight => false,
    }
}

/// `CMMotionManager.sharedManager`.
///
/// The singleton is the documented entry point; a fresh `CMMotionManager` per
/// call would allocate a sensor pipeline just to read a flag. It is autoreleased
/// and owned by CoreMotion, so nothing here releases it.
fn motion_manager() -> *mut AnyObject {
    unsafe { msg_send![class!(CMMotionManager), sharedManager] }
}
