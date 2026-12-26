// SPDX-License-Identifier: MIT
//! Tolerance comparison and per-platform pixel baselines.

use floom_snapshot::{
    PixelSnapshot, Tolerance, assert_pixels, assert_pixels_within, encode_png,
    pixels_golden_path_for,
};
use std::path::PathBuf;
use std::sync::Mutex;

/// `UPDATE_SNAPSHOTS` and `FLOOM_ARTIFACT_DIR` are process-wide, so the tests
/// of this binary take turns instead of racing each other.
static ENVIRONMENT: Mutex<()> = Mutex::new(());

struct CleanEnv {
    update: Option<std::ffi::OsString>,
    artifacts: Option<std::ffi::OsString>,
}

impl CleanEnv {
    fn new() -> Self {
        let update = std::env::var_os("UPDATE_SNAPSHOTS");
        let artifacts = std::env::var_os("FLOOM_ARTIFACT_DIR");
        unsafe {
            std::env::remove_var("UPDATE_SNAPSHOTS");
            std::env::remove_var("FLOOM_ARTIFACT_DIR");
        }
        Self { update, artifacts }
    }
}

impl Drop for CleanEnv {
    fn drop(&mut self) {
        unsafe {
            match self.update.take() {
                Some(value) => std::env::set_var("UPDATE_SNAPSHOTS", value),
                None => std::env::remove_var("UPDATE_SNAPSHOTS"),
            }
            match self.artifacts.take() {
                Some(value) => std::env::set_var("FLOOM_ARTIFACT_DIR", value),
                None => std::env::remove_var("FLOOM_ARTIFACT_DIR"),
            }
        }
    }
}

struct WorkDir(PathBuf);

impl WorkDir {
    fn new(label: &str) -> Self {
        let dir =
            std::env::temp_dir().join(format!("floom-tolerance-{label}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("scratch dir");
        Self(dir)
    }

    fn manifest(&self) -> &str {
        self.0.to_str().expect("utf-8 scratch path")
    }
}

impl Drop for WorkDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn picture(fill: [u8; 4], width: u32, height: u32) -> PixelSnapshot {
    let mut rgba = Vec::with_capacity((width * height * 4) as usize);
    for _ in 0..width * height {
        rgba.extend_from_slice(&fill);
    }
    PixelSnapshot::of_buffer(&rgba, width, height)
}

/// Copy of `base` whose first `count` pixels have their red channel raised by
/// `delta`.
fn drifted(base: &PixelSnapshot, count: usize, delta: u8) -> PixelSnapshot {
    let mut rgba = base.rgba.clone();
    for pixel in 0..count {
        let red = pixel * 4;
        rgba[red] = rgba[red].saturating_add(delta);
    }
    PixelSnapshot::of_buffer(&rgba, base.width, base.height)
}

fn write_golden(manifest: &str, name: &str, snapshot: &PixelSnapshot) {
    unsafe { std::env::set_var("UPDATE_SNAPSHOTS", "1") };
    assert_pixels(snapshot, manifest, name);
    unsafe { std::env::remove_var("UPDATE_SNAPSHOTS") };
}

fn golden_bytes(manifest: &str, name: &str) -> Vec<u8> {
    let path = std::path::Path::new(manifest)
        .join("snapshots")
        .join(format!("{name}.png"));
    std::fs::read(path).expect("golden exists")
}

fn failure_of(run: impl FnOnce() + std::panic::UnwindSafe) -> String {
    let failure = std::panic::catch_unwind(run).expect_err("the comparison must fail");
    failure
        .downcast_ref::<String>()
        .cloned()
        .or_else(|| failure.downcast_ref::<&str>().map(|text| text.to_string()))
        .expect("the panic carries a message")
}

#[test]
fn a_small_drift_inside_the_tolerance_passes_and_leaves_nothing() {
    let _turn = ENVIRONMENT
        .lock()
        .unwrap_or_else(|error| error.into_inner());
    let _env = CleanEnv::new();
    let work = WorkDir::new("passes");
    let manifest = work.manifest();
    let name = "tolerant";

    let base = picture([100, 100, 100, 255], 4, 2);
    write_golden(manifest, name, &base);

    // One of eight pixels moves by 3: inside channel 3 / permille 125 (1/8).
    let moved = drifted(&base, 1, 3);
    assert_pixels_within(
        &moved,
        manifest,
        name,
        Tolerance {
            channel: 3,
            permille: 125,
        },
    );
    assert!(
        !work
            .0
            .join("snapshots")
            .join(format!("{name}-actual.png"))
            .exists(),
        "a picture inside the tolerance writes no artifact"
    );
    assert_eq!(
        golden_bytes(manifest, name),
        encode_png(&base.rgba, base.width, base.height).unwrap(),
        "a passing comparison leaves the golden untouched"
    );
}

#[test]
fn a_drift_beyond_the_channel_or_the_share_fails_and_leaves_the_picture() {
    let _turn = ENVIRONMENT
        .lock()
        .unwrap_or_else(|error| error.into_inner());
    let _env = CleanEnv::new();
    let work = WorkDir::new("fails");
    let manifest = work.manifest();
    let name = "failing";

    let base = picture([100, 100, 100, 255], 4, 2);
    write_golden(manifest, name, &base);
    let before = golden_bytes(manifest, name);

    // One pixel, channel 3, allowed channel 2: fails however generous the share.
    let too_bright = drifted(&base, 1, 3);
    let message = failure_of(|| {
        assert_pixels_within(
            &drifted(&picture([100, 100, 100, 255], 4, 2), 1, 3),
            work.manifest(),
            "failing",
            Tolerance {
                channel: 2,
                permille: 100,
            },
        )
    });
    assert!(
        message.contains("1 of 8 pixels") && message.contains("failing-actual.png"),
        "the failure says how much moved and where the picture is: {message}"
    );
    assert!(too_bright.rgba != base.rgba);

    // Two of eight pixels (250‰) allowed only 249‰: fails on the share.
    let two = drifted(&base, 2, 2);
    let message = failure_of(|| {
        assert_pixels_within(
            &drifted(&picture([100, 100, 100, 255], 4, 2), 2, 2),
            work.manifest(),
            "failing",
            Tolerance {
                channel: 1,
                permille: 249,
            },
        )
    });
    assert!(
        message.contains("2 of 8 pixels") && message.contains("permille 249"),
        "{message}"
    );
    assert!(!two.rgba.is_empty());

    // Same drift at 250‰ passes (the share is inclusive) and leaves no artifact.
    let _ = std::fs::remove_file(work.0.join("snapshots").join("failing-actual.png"));
    assert_pixels_within(
        &two,
        manifest,
        name,
        Tolerance {
            channel: 1,
            permille: 250,
        },
    );
    assert!(
        !work
            .0
            .join("snapshots")
            .join(format!("{name}-actual.png"))
            .exists()
    );

    assert_eq!(golden_bytes(manifest, name), before, "golden untouched");
}

#[test]
fn a_size_change_fails_whatever_the_tolerance() {
    let _turn = ENVIRONMENT
        .lock()
        .unwrap_or_else(|error| error.into_inner());
    let _env = CleanEnv::new();
    let work = WorkDir::new("size");
    let manifest = work.manifest();

    let base = picture([10, 20, 30, 255], 4, 2);
    write_golden(manifest, "sized", &base);
    let before = golden_bytes(manifest, "sized");

    let half = picture([10, 20, 30, 255], 2, 2);
    let message = failure_of(|| {
        assert_pixels_within(
            &picture([10, 20, 30, 255], 2, 2),
            work.manifest(),
            "sized",
            Tolerance {
                channel: 255,
                permille: 1000,
            },
        )
    });
    assert!(
        message.contains("4x2") || message.contains("2x2"),
        "the failure names the sizes: {message}"
    );
    assert!(work.0.join("snapshots").join("sized-actual.png").exists());
    assert!(!half.rgba.is_empty());
    assert_eq!(golden_bytes(manifest, "sized"), before);
}

#[test]
fn a_platform_baseline_wins_over_the_shared_golden() {
    let _turn = ENVIRONMENT
        .lock()
        .unwrap_or_else(|error| error.into_inner());
    let _env = CleanEnv::new();
    let work = WorkDir::new("platform");
    let manifest = work.manifest();
    let platform = std::env::consts::OS;

    let shared = picture([10, 20, 30, 255], 4, 2);
    let local = picture([200, 100, 50, 255], 4, 2);
    write_golden(manifest, "ppi", &shared);

    let baseline = work.0.join("snapshots").join(format!("ppi.{platform}.png"));
    std::fs::write(
        &baseline,
        encode_png(&local.rgba, local.width, local.height).unwrap(),
    )
    .expect("write platform baseline");
    assert_eq!(pixels_golden_path_for(manifest, "ppi", platform), baseline);

    // The platform baseline is the one compared: it passes, the shared picture fails.
    assert_pixels(&local, manifest, "ppi");
    let message =
        failure_of(|| assert_pixels(&picture([10, 20, 30, 255], 4, 2), work.manifest(), "ppi"));
    assert!(
        message.contains("ppi-actual.png"),
        "the failure names the actual picture: {message}"
    );

    // Without an override the shared golden is used again.
    std::fs::remove_file(&baseline).unwrap();
    assert_pixels(&shared, manifest, "ppi");
}

#[test]
fn an_ordinary_compare_never_rewrites_a_golden() {
    let _turn = ENVIRONMENT
        .lock()
        .unwrap_or_else(|error| error.into_inner());
    let _env = CleanEnv::new();
    let work = WorkDir::new("passive");
    let manifest = work.manifest();
    let name = "passive";

    let base = picture([40, 50, 60, 255], 4, 2);
    write_golden(manifest, name, &base);
    let before = golden_bytes(manifest, name);

    assert_pixels(&base, manifest, name);
    let message = failure_of(|| {
        assert_pixels(
            &picture([200, 200, 200, 255], 4, 2),
            work.manifest(),
            "passive",
        )
    });
    assert!(message.contains("passive-actual.png"), "{message}");
    assert_eq!(
        golden_bytes(manifest, name),
        before,
        "only UPDATE_SNAPSHOTS=1 may rewrite a golden"
    );

    // And the explicit switch still does rewrite it.
    write_golden(manifest, name, &picture([200, 200, 200, 255], 4, 2));
    assert_ne!(golden_bytes(manifest, name), before);
}
