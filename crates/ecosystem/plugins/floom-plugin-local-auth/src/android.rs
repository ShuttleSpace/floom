//! Android local authentication via `KeyguardManager` over JNI.
//!
//! `androidx.biometric.BiometricPrompt` needs androidx and a `FragmentActivity`,
//! which `hasCode="false"` `NativeActivity` builds have not. `KeyguardManager`
//! (API 16+) gives `isDeviceSecure()` for [`available_biometric`] and
//! `createConfirmDeviceCredentialIntent()` for the credential prompt;
//! `FEATURE_FINGERPRINT` supplies the modality (never guess Face).
//! `authenticate` reports unavailable: `onActivityResult` is not forwarded.

use super::BiometricKind;
use floom_platform_android::jni::{self as bridge, JniExt};
use jni::objects::JValue;

/// `LocalAuthPlugin`'s class, as `ClassLoader.loadClass` expects it.
const CLASS: &str = "dev.floom.plugin.local_auth.LocalAuthPlugin";

/// `LocalAuthPlugin.BIOMETRIC_NONE`.
const BIOMETRIC_NONE: i32 = 0;
/// `LocalAuthPlugin.BIOMETRIC_FINGERPRINT`.
const BIOMETRIC_FINGERPRINT: i32 = 1;

pub fn available_biometric() -> BiometricKind {
    bridge::with_env(|env| {
        let class = class(env)?;
        let context = bridge::activity(env)?;
        let kind = env
            .call_static_method(
                &class,
                jni::jni_str!("availableBiometric"),
                jni::jni_sig!("(Landroid/content/Context;)I"),
                &[JValue::Object(&context)],
            )
            .e()?
            .i()
            .e()?;
        Ok(match kind {
            BIOMETRIC_FINGERPRINT => BiometricKind::Fingerprint,
            _ => BiometricKind::None,
        })
    })
    .unwrap_or(BiometricKind::None)
}

pub fn authenticate(reason: &str) -> Result<(), String> {
    if reason.is_empty() {
        return Err("local-auth: the prompt reason is empty".into());
    }
    let reason_for_msg = reason.to_string();
    bridge::with_env(|env| {
        let class = class(env)?;
        let context = bridge::activity(env)?;
        let reason = env.new_string(reason).e()?;
        let launched = env
            .call_static_method(
                &class,
                jni::jni_str!("authenticate"),
                jni::jni_sig!("(Landroid/content/Context;Ljava/lang/String;)Z"),
                &[JValue::Object(&context), JValue::Object(&reason)],
            )
            .e()?
            .z()
            .e()?;
        if !launched {
            // The platform returns null when no credential is enrolled; there
            // is nothing to prompt for.
            return Err(
                "local-auth: the device has no enrolled credential, so there is \
                 nothing to authenticate against"
                    .into(),
            );
        }
        Err(format!(
            "local-auth: the device-credential prompt was launched for {reason_for_msg:?}, \
             but its result arrives in onActivityResult, which the \
             hasCode=\"false\" NativeActivity does not forward to Floom. \
             Treat this call as \"prompt shown\", not \"authenticated\"."
        ))
    })
}

fn class<'local>(env: &mut jni::Env<'local>) -> Result<jni::objects::JClass<'local>, String> {
    bridge::app_class(env, CLASS)
}
