//! Android share via `SharePlugin`.
//!
//! Java capability; this file carries the ask over JNI. `share_text` is a
//! permissionless `ACTION_SEND` with `EXTRA_TEXT`. `share_files` refuses:
//! since API 24 `file://` throws `FileUriExposedException` and `content://`
//! needs an androidx `FileProvider` `<provider>` in the manifest, absent in
//! `hasCode="false"` `NativeActivity` apps. Wiring files up is app-level.

use floom_platform_android::jni::{self as bridge, JniExt};
use jni::objects::JValue;

/// `SharePlugin`'s class, as `ClassLoader.loadClass` expects it.
const CLASS: &str = "dev.floom.plugin.share.SharePlugin";

pub fn share_text(text: &str) -> Result<(), String> {
    if text.is_empty() {
        // An empty `EXTRA_TEXT` shows a chooser with nothing to share, and the
        // target app gets a blank body. That is a caller bug worth naming.
        return Err("share_text: the text to share is empty".into());
    }
    bridge::with_env(|env| {
        let class = class(env)?;
        let context = bridge::activity(env)?;
        let body = env.new_string(text).e()?;
        let shared = env
            .call_static_method(
                &class,
                jni::jni_str!("shareText"),
                jni::jni_sig!("(Landroid/content/Context;Ljava/lang/String;)Z"),
                &[JValue::Object(&context), JValue::Object(&body)],
            )
            .e()?
            .z()
            .e()?;
        if shared {
            Ok(())
        } else {
            Err("share_text: SharePlugin.shareText reported the chooser did not start".into())
        }
    })
}

pub fn share_files(paths: &[&str]) -> Result<(), String> {
    if paths.is_empty() {
        return Err("share_files: no paths given".into());
    }
    // The paths are checked before the reason is reported: a caller that passed
    // a typo deserves to hear about the typo, not about FileProvider.
    for path in paths {
        if !std::path::Path::new(path).exists() {
            return Err(format!("share_files: no such file: {path}"));
        }
    }
    Err(
        "share_files: sharing files needs a content:// URI from a FileProvider, \
         which this app does not declare (it is an androidx class and the app is \
         hasCode=\"false\"). Add androidx.core plus a <provider> with \
         android:authorities=\"${applicationId}.fileprovider\" to the manifest, \
         then pass that authority to this plugin. Text sharing works today."
            .into(),
    )
}

fn class<'local>(env: &mut jni::Env<'local>) -> Result<jni::objects::JClass<'local>, String> {
    bridge::app_class(env, CLASS)
}
