//! Android URL opening via `Intent.ACTION_VIEW` over JNI.
//!
//! No `createChooser`: opening a URL targets the user's default handler, unlike
//! `floom-plugin-share`. `startActivity` exceptions
//! (`ActivityNotFoundException`, `FileUriExposedException` on API 24+) reach
//! the caller as `Err` verbatim.

use floom_platform_android::jni::{self as jni_helpers, JniExt, obj};
use jni::objects::{JObject, JValue};

pub fn open_url(url: &str) -> Result<(), String> {
    jni_helpers::with_env(|env| {
        let activity = jni_helpers::activity(env)?;
        let intent_class = env
            .find_class(jni::jni_str!("android/content/Intent"))
            .e()?;
        let uri_class = env.find_class(jni::jni_str!("android/net/Uri")).e()?;

        // `Uri.parse(url)` — the Intent constructor takes a `Uri`, not a
        // string, so the URL is parsed on the Java side where the platform's
        // own parser does the work.
        let url_arg: JObject = env.new_string(url).e()?.into();
        let uri = env
            .call_static_method(
                &uri_class,
                jni::jni_str!("parse"),
                jni::jni_sig!("(Ljava/lang/String;)Landroid/net/Uri;"),
                &[obj(&url_arg)],
            )
            .and_then(|v| v.l())
            .e()?;

        // `ACTION_VIEW` is a `static final String` on `Intent`, fetched by
        // name so the wire format is the platform's, not a literal copy.
        let action = env
            .get_static_field(
                &intent_class,
                jni::jni_str!("ACTION_VIEW"),
                jni::jni_sig!("Ljava/lang/String;"),
            )
            .e()?
            .l()
            .e()?;

        // `new Intent(action, uri)`.
        let intent = env
            .new_object(
                &intent_class,
                jni::jni_sig!("(Ljava/lang/String;Landroid/net/Uri;)V"),
                &[JValue::Object(&action), JValue::Object(&uri)],
            )
            .e()?;

        // `startActivity` returns `void`, so only the error path matters —
        // and a thrown exception arrives as that error.
        env.call_method(
            &activity,
            jni::jni_str!("startActivity"),
            jni::jni_sig!("(Landroid/content/Intent;)V"),
            &[JValue::Object(&intent)],
        )
        .e()?;
        Ok(())
    })
}
