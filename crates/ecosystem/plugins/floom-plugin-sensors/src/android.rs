//! Android sensor availability via `SensorsPlugin`.
//!
//! `SensorManager` is Java; this file only carries the ask across JNI.
//! `getDefaultSensor(type)` is used rather than matching `getSensorList(TYPE_ALL)`
//! (which returns vendor-specific, wakeup and composite duplicates) because it
//! is the platform's own answer for the default sensor of a kind, or `null`.
//! The host test's "no sensors" holds only on the desktop arm

use super::SensorKind;
use floom_platform_android::jni::{self as bridge, JniExt};
use jni::objects::JValue;

/// `SensorsPlugin`'s class, as `ClassLoader.loadClass` expects it.
const CLASS: &str = "dev.floom.plugin.sensors.SensorsPlugin";

/// `android.hardware.Sensor` type constants.
///
/// These are `static final int`s on `Sensor`, stable since API 1 (barometer
/// since API 3, light since API 3), so they are named here rather than fetched
/// through JNI: a lookup that fails would turn "the device has no barometer"
/// into "the device has no barometer", which is the same answer for the wrong
/// reason and would hide a broken bridge.
const TYPE_ACCELEROMETER: i32 = 1;
const TYPE_MAGNETIC_FIELD: i32 = 2;
const TYPE_GYROSCOPE: i32 = 4;
const TYPE_LIGHT: i32 = 5;
const TYPE_PRESSURE: i32 = 6;
const TYPE_PROXIMITY: i32 = 8;

pub fn available_sensors() -> Vec<SensorKind> {
    SensorKind::all()
        .iter()
        .copied()
        .filter(|kind| is_sensor_available(*kind))
        .collect()
}

pub fn is_sensor_available(kind: SensorKind) -> bool {
    bridge::with_env(|env| Ok(has_sensor(env, sensor_type(kind))?)).unwrap_or(false)
}

/// The `Sensor.TYPE_*` constant for a crate kind.
fn sensor_type(kind: SensorKind) -> i32 {
    match kind {
        SensorKind::Accelerometer => TYPE_ACCELEROMETER,
        SensorKind::Gyroscope => TYPE_GYROSCOPE,
        SensorKind::Magnetometer => TYPE_MAGNETIC_FIELD,
        SensorKind::Barometer => TYPE_PRESSURE,
        SensorKind::Proximity => TYPE_PROXIMITY,
        SensorKind::AmbientLight => TYPE_LIGHT,
    }
}

/// `SensorManager.getDefaultSensor(type) != null`.
fn has_sensor(env: &mut jni::Env, sensor_type: i32) -> Result<bool, String> {
    let class = class(env)?;
    let context = bridge::activity(env)?;
    let present = env
        .call_static_method(
            &class,
            jni::jni_str!("hasSensor"),
            jni::jni_sig!("(Landroid/content/Context;I)Z"),
            &[JValue::Object(&context), JValue::Int(sensor_type)],
        )
        .e()?
        .z()
        .e()?;
    Ok(present)
}

fn class<'local>(env: &mut jni::Env<'local>) -> Result<jni::objects::JClass<'local>, String> {
    bridge::app_class(env, CLASS)
}
