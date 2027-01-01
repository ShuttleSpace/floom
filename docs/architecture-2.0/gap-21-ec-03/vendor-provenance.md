# EC-03D — Vendor Provenance and Integrity

**Scope:** 13 vendor packages resolved by path in the controlled workspaces: 12 packages under `crates/vendor/floem-winit/` (root and flo-editor) and 1 package at `crates/vendor/floom-winit-ohos/` (root lock path). This review does not start VND-01 and makes no vendor synchronization, patch maintenance, upstream migration or remediation change.

## 1. `crates/vendor/floem-winit` — 12 packages

Packages: `dpi` 0.1.2, `floem-winit` 25.10.0, `floem-winit-android`, `floem-winit-appkit`, `floem-winit-common`, `floem-winit-core`, `floem-winit-orbital`, `floem-winit-uikit`, `floem-winit-wayland`, `floem-winit-web`, `floem-winit-win32`, `floem-winit-x11` (all 25.10.0 except `dpi`). Root and flo-editor patch declarations map `floem-winit`, `floem-winit-core` and `dpi` to this tree.

### Upstream identity and archive

| Item | Observed |
|---|---|
| Upstream repository | `https://github.com/lapce/winit` |
| Pinned upstream commit | `133268de675a4fda70816d78a7a1435eb972fea1` |
| Commit API | `https://api.github.com/repos/lapce/winit/commits/133268de675a4fda70816d78a7a1435eb972fea1` |
| Upstream commit tree | `a15beaea5911712d5e2bab1d9473ad84585ebc1d` |
| Commit date / parents | `2025-10-09T10:51:23Z`; `262a8c661e4e1e782410a5903564e0a66c3c095e`, `10f21090ced99d45370607148167ec88622fe2d0` |
| Upstream tarball URL | `https://codeload.github.com/lapce/winit/tar.gz/133268de675a4fda70816d78a7a1435eb972fea1` |
| Upstream tarball SHA-256 | `c8df8a8bc22096025071b5e1cf75337c063d0c25f30fa2f36244fa931e3d9815` |
| Local path | `crates/vendor/floem-winit` (tracked; clean at baseline HEAD) |

`EC03-F-04` is `VERIFIED` for upstream commit/tree identity and archive retrieval: the commit exists upstream, the fetched tarball corresponds to the pinned commit, and the local tree is based on that upstream tree with the documented differences below.

### Local file-level comparison

Comparison used SHA-256 of regular files and symlink targets, walking all tracked/archive entries (including symlinks) and ignoring `.git` metadata. Local tree has **301 entries**, upstream archive has **298 entries**. Excluding the tracked Cargo marker `.cargo-ok`, local has 300 entries vs upstream 298: **2 local-only project entries** and **0 upstream-only entries**; **24 common entries are modified**.

- Local-only: `NOTICE.md` (project documentation), `winit-uikit/src/app_delegate.rs` (project-added source), `.cargo-ok` (tracked Cargo marker, not upstream).
- Modified: 24 files. **14 are formatting-only** after normalizing whitespace and commas (line wrapping/import ordering style): `winit-appkit/src/app.rs`, `winit-appkit/src/view.rs`, `winit-core/src/event.rs`, `winit-orbital/src/event_loop.rs`, `winit-uikit/src/app_state.rs`, `winit-uikit/src/view.rs`, `winit-web/src/web_sys/canvas.rs`, `winit-win32/src/event_loop.rs`, `winit-win32/src/window_state.rs`, `winit-x11/src/dnd.rs`, `winit-x11/src/event_loop.rs`, `winit-x11/src/event_processor.rs`, `winit-x11/src/util/input.rs`, `winit-x11/src/window.rs`. **10 are substantive or other**.

Substantive/other local differences observed (detailed per-file hashes in `raw/vendor-verification.json`):

| File | Observed local modification |
|---|---|
| `.github/dependabot.yaml` | Web script path changed from upstream layout to `crates/floom/src/platform_impl/web/script` |
| `winit-android/src/keycodes.rs` | Control characters no longer mapped as `Key::Character`; Tab/Enter/Escape/Backspace fall through to named-key mapping |
| `winit-uikit/Cargo.toml` | Adds UIKit scene-lifecycle features (`UIScene`, `UISceneConfiguration`, `UISceneDefinitions`, `UISceneOptions`, `UISceneSession`, `UIWindowScene`) |
| `winit-uikit/src/event_loop.rs` | Installs a custom `AppDelegate` via `UIApplication::main(None, Some(&delegate_class), ...)` |
| `winit-uikit/src/lib.rs` | Adds `mod app_delegate; pub use self::app_delegate::set_on_open_url;` |
| `winit-uikit/src/window.rs` | iOS 26+ scene-lifecycle attach and early window registration changes |
| `winit-wayland/src/seat/pointer/relative_pointer.rs` | Import ordering (non-substantive) |
| `winit-web/src/event_loop/runner.rs` | Re-entrancy guard/queueing for nested event-loop iterations, `apply_control_flow` borrow fallback, and multiple temporary `WIT-EVENT`/`WIT-RUN` diagnostic logs |
| `winit/Cargo.toml` | Description text `Floem` → `Floom` |
| `winit/src/lib.rs` | iOS `set_on_open_url` re-export |

`winit-uikit/src/app_delegate.rs` (local-only, 265 lines) implements a custom `UIApplicationDelegate`/`UISceneDelegate` for open-URL and scene-lifecycle handling.

### Documentation claim and assessment

- `crates/vendor/floem-winit/NOTICE.md` states local changes are limited to `set_on_open_url`/share cold-start and "Otherwise byte-identical to upstream 133268de".
- Observed differences contradict "otherwise byte-identical": 24 modified files include substantive Android keycodes, UIKit scene/app-delegate, Web re-entrancy + diagnostic logs, Cargo metadata/features and other changes; the local tree adds `app_delegate.rs`, `NOTICE.md` and a tracked `.cargo-ok`.
- `EC03-F-05` (`PARTIALLY VERIFIED`): upstream base identity is verified and the file-level local delta is enumerated, but the repository does not fully document rationale/authorship for every extra change; this is not a clean upstream tree.
- `EC03-F-08` (`MISMATCH`): the NOTICE/README local-delta claim conflicts with the observed file delta.

## 2. `crates/vendor/floom-winit-ohos` — 1 package

**Declared package:** `floom-winit-ohos 0.4.11` (frozen; declared in root `Cargo.toml`, nothing in the workspace depends on it; root lock path package). It is a renamed/modified copy of published crate `tgui-winit-ohos 0.4.11`.

### Published crate reference

| Item | Observed |
|---|---|
| Published crate URL | `https://static.crates.io/crates/tgui-winit-ohos/tgui-winit-ohos-0.4.11.crate` |
| Published crate SHA-256 | `5af92abcbd0be886ac0ccadcfefa3134dd2fc0d1524535b9d5e176d55426a7e7` |
| Official index checksum | `5af92abcbd0be886ac0ccadcfefa3134dd2fc0d1524535b9d5e176d55426a7e7` (matched) |
| Upstream published files | 16 |
| Local tracked files | 14 (`git ls-files`); local filesystem also has ignored `Cargo.lock` and `target/` |

- `EC03-F-06` (`VERIFIED`): the published `tgui-winit-ohos 0.4.11` crate archive checksum matches the official crates.io index; this is the strongest exact upstream reference for the 0.4.11 artifact.
- Local tracked-only files: `NOTICE.md`, `patch/README.md`, `patch/retarget-to-floem-winit-core.patch`.
- Upstream-only files: `.cargo_vcs_info.json`, `.serena/.gitignore`, `.serena/project.yml`, `Cargo.lock`, `Cargo.toml.orig`.
- Modified tracked files (6): `Cargo.toml`, `src/event_loop.rs`, `src/ffi.rs`, `src/keycodes.rs`, `src/lib.rs`, `src/log.rs`. The local ignored `Cargo.lock` exists separately and is not tracked.

### VCS and Git repository inspection

- Upstream `.cargo_vcs_info.json` records Git commit `5ade05c042e0139693d80d31c4d8fd823aa41674` with `"dirty": true`.
- GitHub API confirms that commit exists in `https://github.com/taoyuan11/tgui-winit-ohos` with tree `c156212d4c9a2f0dbe57251bbe1c91d37d6a0432`; the repository has no tags identifying `0.4.11` (default branch `main` observed).
- The GitHub commit tarball (`sha256:3307545bfb6e64b4b2a3eba0668168c0a2ad7e302b4b158a2bdbb8910924222b`) differs from the published crate: **4 crate-only files** (`.cargo_vcs_info.json`, `Cargo.lock`, `Cargo.toml.orig`, `publish.bat`), **0 git-only files**, and **8 modified files** (`.serena/.gitignore`, `.serena/project.yml`, `Cargo.toml`, `README.md`, `src/app.rs`, `src/event_loop.rs`, `src/ffi.rs`, `src/lib.rs`).
- `EC03-F-07` (`NOT VERIFIED`): no clean upstream Git revision matching the published `0.4.11` crate source was established; the named commit exists but its tree differs from the published crate and the crate's VCS metadata marks the tree dirty. The published crate remains the exact upstream artifact reference.

### Local modifications and documentation claim

- `crates/vendor/floom-winit-ohos/NOTICE.md` claims "Two renames, no logic change" (package/crate renaming from `tgui` to `floom`).
- Observed local substantive changes include:
  - `Cargo.toml`: rename to `floom-winit-ohos`/`floom_winit_ohos`, Frozen description, `floem-winit-core` and Git-pinned `dpi` dependencies to unify crate instances;
  - `src/ffi.rs`: removes the `Send` bound on `RuntimeApplication`, adds `Handoff<T>` unsafe `Send` wrapper, `runtime_new_take`, and expr-based factory support;
  - `src/event_loop.rs`: redraw-readiness state handling (`take_redraw_ready`) restructured and additional logging/behavior changes;
  - `src/lib.rs`: adds `RUNTIME_EVENT_LOOP_PROXY` accessors, extra re-exports and expression-based `export_ohos_winit_app!` macro;
  - `src/keycodes.rs`: import reordering (non-substantive); `src/log.rs`: log tag rename (non-substantive).
- Local ignored/untracked `Cargo.lock` and `target/` exist; `Cargo.lock` is not tracked and its content was not provenance-verified.
- `EC03-F-09` (`PARTIALLY VERIFIED`): upstream published crate identity is verified and local delta files are enumerated, but local changes exceed the NOTICE's "two renames, no logic change" claim and the ignored local lockfile is outside tracked provenance.
- `EC03-F-08` (`MISMATCH`): NOTICE documentation understates the observed substantive local delta.

## 3. Vendor status summary

| Package set | Packages | Upstream identity | Local delta / integrity | Overall package-level status |
|---|---:|---|---|---|
| `floem-winit` (root + editor path) | 12 | `VERIFIED` (`EC03-F-04`) | `PARTIALLY VERIFIED` (`EC03-F-05`); docs `MISMATCH` (`EC03-F-08`) | `PARTIALLY VERIFIED` |
| `floom-winit-ohos` (root path) | 1 | published crate `VERIFIED` (`EC03-F-06`); exact clean VCS `NOT VERIFIED` (`EC03-F-07`) | `PARTIALLY VERIFIED` (`EC03-F-09`); docs `MISMATCH` (`EC03-F-08`) | `PARTIALLY VERIFIED` |

All 13 vendor packages are also path-tracked in this repository (see `path-provenance.md`); upstream-derived base identity is distinguished from project-specific modifications. File-level comparison does not establish authorship or intent of changes and does not prove absence of malicious code. No vendor file was changed.

**Recommended next governance step (not authorization for remediation):** Owner may separately decide whether to reconcile vendor NOTICE/README delta records and establish provenance for the ignored local `Cargo.lock`; those decisions are outside EC-03.
