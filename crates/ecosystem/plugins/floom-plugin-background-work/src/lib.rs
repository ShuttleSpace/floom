//! Ask the OS to bring this app back at a time (`docs/plugins.md` A8).
//!
//! `hasCode="false"` `NativeActivity` has no Java classes, so alarm callbacks,
//! WorkManager `Worker`s and `BGTaskScheduler` handlers are unavailable; an
//! `AlarmManager` alarm whose `PendingIntent` starts the activity needs none —
//! the app's lifecycle is the callback ([`schedule_app_launch`]). `Ok(())` means
//! accepted via inexact `setAndAllowWhileIdle`; exact needs `SCHEDULE_EXACT_ALARM`.
//! For a delayed notification persist the debt, then post with delay `None`.
use std::time::{SystemTime, UNIX_EPOCH};

#[cfg(target_os = "android")]
mod android;

/// Ask the OS to start this app at `at` (Android only).
///
/// A second call replaces the first alarm; [`cancel_scheduled_app_launch`]
/// withdraws it.
pub fn schedule_app_launch(at: SystemTime) -> Result<(), String> {
    // The epoch conversion is shared by the one arm that has a use for it,
    // so the validation lives here: every platform's refusal is checked
    // before dispatch too, and a nonsense time is nonsense everywhere.
    let millis = at
        .duration_since(UNIX_EPOCH)
        .map_err(|_| format!("schedule_app_launch: {at:?} is before the Unix epoch"))?
        .as_millis() as i64;

    #[cfg(target_os = "android")]
    {
        return android::schedule_app_launch(millis);
    }
    #[cfg(not(target_os = "android"))]
    {
        let _ = millis;
        #[cfg(target_os = "ios")]
        let reason = "schedule_app_launch: iOS offers an app no way to wake or launch \
                      itself at a chosen time — BGTaskScheduler is opportunistic (the \
                      system decides when, and it cannot launch UI) and timers die with \
                      the process. The nearest capability is a user notification with a \
                      trigger, which is the notifications plugin's own scheduling arm";
        #[cfg(target_env = "ohos")]
        let reason = "schedule_app_launch: OpenHarmony has no scheduled-launch bridge \
                      in this crate yet";
        #[cfg(not(any(target_os = "ios", target_env = "ohos")))]
        let reason = "schedule_app_launch: the session manager owns sleep and wake — \
                      work that must run while this app is closed is a system service \
                      (launchd, a systemd timer, Task Scheduler), which is the app's \
                      deployment concern, not a plugin call";
        Err(reason.to_string())
    }
}

/// Withdraw the ask made by [`schedule_app_launch`].
///
/// Cancelling when nothing is scheduled is `Ok(())`: after the call no
/// alarm is pending, which is the whole contract.
pub fn cancel_scheduled_app_launch() -> Result<(), String> {
    #[cfg(target_os = "android")]
    {
        return android::cancel_scheduled_app_launch();
    }
    #[cfg(not(target_os = "android"))]
    {
        // The same platform positions as scheduling: iOS cannot hold an ask
        // to cancel, and the desktops never accepted one.
        #[cfg(target_os = "ios")]
        let reason = "cancel_scheduled_app_launch: iOS has no scheduled-launch ask to \
                      withdraw (see schedule_app_launch)";
        #[cfg(target_env = "ohos")]
        let reason = "cancel_scheduled_app_launch: OpenHarmony has no scheduled-launch \
                      ask to withdraw (see schedule_app_launch)";
        #[cfg(not(any(target_os = "ios", target_env = "ohos")))]
        let reason = "cancel_scheduled_app_launch: the desktops never accepted a \
                      scheduled-launch ask (see schedule_app_launch)";
        Err(reason.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// On every non-Android target, the refusal names the platform's actual
    /// position — the iOS one says what the system *can* do instead, the
    /// desktop one says whose job the work is. A refusal that said only
    /// "not supported" would hide both.
    #[cfg(not(target_os = "android"))]
    #[test]
    fn the_refusal_names_the_platforms_position() {
        let err = schedule_app_launch(SystemTime::now()).unwrap_err();
        #[cfg(target_os = "ios")]
        assert!(err.contains("BGTaskScheduler"), "{err}");
        #[cfg(target_env = "ohos")]
        assert!(err.contains("OpenHarmony"), "{err}");
        #[cfg(not(any(target_os = "ios", target_env = "ohos")))]
        assert!(err.contains("system service"), "{err}");
    }

    /// A time before the epoch is nonsense on every platform, and the
    /// nonsense is caught before any platform is reached.
    #[test]
    fn a_time_before_the_epoch_is_refused_everywhere() {
        let before = UNIX_EPOCH - std::time::Duration::from_secs(1);
        let err = schedule_app_launch(before).unwrap_err();
        assert!(err.contains("before the Unix epoch"), "{err}");
    }
}
