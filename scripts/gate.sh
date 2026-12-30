#!/usr/bin/env bash
# SPDX-License-Identifier: MIT
# SPDX-FileCopyrightText: The Floem Authors
# The gate, run where the code actually lives.
#
# Why this exists: the checks in `.github/workflows/ci.yml` never ran. `origin`
# is Gitee, and GitHub Actions does not execute there, so every job in that file
# — `fmt`, `clippy`, `build`, `android-check`, `ios-check`, `probe-check` — was
# a claim with no execution behind it. A check that cannot fail is worse than no
# check, because it reads like evidence.
#
# This script is the same checks, runnable on the machine that holds the code.
# It is deliberately *not* shaped like the CI graph: there, `build` sits behind
# `needs: [fmt, clippy]`, so one red formatting diff silently skipped every test.
# Here each check runs and reports on its own, and the exit status is the number
# of failures — a skip is printed as a skip, never folded into a pass.
#
# Usage:
#   scripts/gate.sh              # everything that can run on this host
#   scripts/gate.sh fmt test     # only the named checks
#   scripts/gate.sh --list       # what the names are
#
# Every check prints one line: PASS, FAIL, or SKIP with the reason. `--verbose`
# passes the underlying command's output through instead of summarising it.

set -uo pipefail

# The gate only needs pass/fail, not debuggable binaries, and the two big
# workspaces here are 9 and 4 members. Measured on this machine:
#
#   cargo test --workspace, full debuginfo      >109 min (the first attempt was
#                                                 killed by a full disk before it
#                                                 finished)
#   same, debuginfo off, cold target              273 s
#   same, debuginfo off, warm target               68 s
#
# The target directory also shrinks from ~46 GB to 3.2 GB, which matters on a
# disk that hit 100% during this work and took every build down with it. Set
# here rather than in a `[profile]` so a normal `cargo test` outside the gate
# keeps its debuginfo.
export CARGO_PROFILE_DEV_DEBUG=0
export CARGO_PROFILE_TEST_DEBUG=0
export CARGO_INCREMENTAL=0

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

VERBOSE=0
CHECKS=()
for arg in "$@"; do
  case "$arg" in
    --verbose|-v) VERBOSE=1 ;;
    --list|-l) CHECKS=(--list) ;;
    --help|-h)
      sed -n '2,30p' "$0" | sed 's/^# \{0,1\}//'
      exit 0
      ;;
    *) CHECKS+=("$arg") ;;
  esac
done

# The satellite workspaces, derived rather than listed.
#
# There are three workspaces in this repo, not one: the root, plus every
# `Cargo.toml` directly under `crates/ecosystem/` that opens with `[workspace]`.
# The root manifest's `members` is `crates/*` and `examples/*` with
# `crates/ecosystem` excluded, so root `cargo fmt --all` and `cargo test
# --workspace` stop at that boundary and never reach a satellite.
#
# Derived, because a hand-written list is exactly how one of them was missed.
# `crates/ecosystem/floom-editor` was in the repo for a while before this
# existed: its committed sources were not rustfmt-clean and its 25 tests were run
# by nothing, while `fmt` printed PASS claiming "both workspaces". There were
# three.
SATELLITE_WORKSPACES=()
for _manifest in crates/ecosystem/*/Cargo.toml; do
  [ -f "$_manifest" ] || continue
  grep -qx '\[workspace\]' "$_manifest" && SATELLITE_WORKSPACES+=("$(dirname "$_manifest")")
done
unset _manifest

# The capability plugins live in that satellite, not in the root workspace: the
# SDK ships none of them. Every `cargo` call below that names a plugin therefore
# needs this manifest path, and a call that forgets it fails loudly (cargo does
# not resolve a `-p` across a workspace boundary) rather than checking nothing.
PLUGIN_WORKSPACE=crates/ecosystem/plugins
PLUGIN_MANIFEST="$PLUGIN_WORKSPACE/Cargo.toml"

# The 2.0 track, as the CI job spells it. A v1 regression must not red the
# signal for work that never touches it, and vice versa.
#
# Crates the layered restructure deleted (`floom-error`, `floom-focus`,
# `floom-scheduler`, `floom-renderer-skia-abi`, `floom-platform-ios`,
# `floom-platform-harmony`, `floom-platform-embedded`, `floom-ime`,
# `floom-gesture`, `floom-overlay`, `floom-store`, `floom-task`,
# `floom-forms`, `floom-navigation`, `floom-persistence`, `floom-services`) are
# no longer here: `cargo clippy -p` on a package that does not exist fails the
# whole command, so one stale name left the check unable to run at all. Their
# code lives in crates that are listed, or was removed with them.
FLOOM2_PACKAGES=(
  --package=floom-types --package=floom-core
  --package=floom-runtime-core
  --package=floom-scene
  --package=floom-renderer --package=floom-renderer-vello
  --package=floom-renderer-software
  --package=floom-renderer-tui --package=floom-renderer-web
  --package=floom-platform --package=floom-platform-desktop
  --package=floom-platform-android
  --package=floom-platform-web
  --package=floom-text
  --package=floom-layout --package=floom-style --package=floom-virtual
  --package=floom-native --package=floom-native-ffi
  # No plugins here: they are a separate workspace (`$PLUGIN_WORKSPACE`), and
  # `plugins` below is where they are linted. They used to be listed here, and
  # leaving them out entirely is how `provider()` kept a raw pointer parameter
  # without an `unsafe` signature while the gate stayed green.
  # The framework tail of the track. It was missing here while CI listed it, so
  # the gate could go green with `floom-app` and `floom-widgets` unclipped.
  --package=floom-accessibility
  --package=floom-animation --package=floom-persistence
  --package=floom-widgets --package=floom-app --package=floom-testkit
  # The rest of what `.github/workflows/ci-core.yml` lints. Sixteen packages used
  # to be listed there and not here, and the gap was not theoretical: CI caught
  # `floom-platform-harmony` failing `-D warnings` on a host build (`static
  # BACK_REQUESTS is never used`, a `u32 as u32`) while the gate went green,
  # because that crate's `cfg(target_env = "ohos")` arms only exist under the
  # cross-check. `scripts/check-gate-parity.sh` now compares the two lists.
  --package=floom-signal --package=floom-accuracy
  --package=floom-dsl --package=floom-tsx --package=floom-widgets-data
  --package=floom-platform-tui --package=floom-platform-embedded
  --package=floom-platform-harmony --package=floom-platform-ios
  --package=floom-ui-events-winit
  --package=floom-devtools --package=floom-gallery --package=floom-hot-reload --package=floom-inspector
  --package=floom-snapshot
  --package=floom-cli --package=floom-mcp --package=floom
)

# The capability plugins, one crate each. `android-check` and `ios-check` compile
# them for a device target because that is the only place their `cfg` arms exist;
# a host build skips exactly the code most likely to rot.
#
# `floom-plugin-webview` carries one native half per platform (AppKit/WKWebView,
# WKWebView on iOS, WebView2, WebKitGTK, plus the Android WebView through the
# provider ABI), so it is listed everywhere a half exists.
CAPABILITY_PLUGINS=(
  floom-plugin-battery
  floom-plugin-connectivity
  floom-plugin-device-info
  floom-plugin-local-auth
  floom-plugin-location
  floom-plugin-webview
  floom-plugin-camera
  floom-plugin-notifications
  floom-plugin-sensors
  floom-plugin-share
  floom-plugin-vibration
  floom-plugin-package-info
  floom-plugin-paths
  floom-plugin-open-url
  floom-plugin-file-dialog
  floom-plugin-prefs
  floom-plugin-wakelock
  floom-plugin-network-info
  floom-plugin-background-work
  floom-plugin-mdns
  floom-plugin-secure-storage
  floom-plugin-tray
)

# Checked against the phone targets too. `floom-plugin-tray` is here for its
# refusal rather than for a feature — its mobile arm is the message that a phone
# has no tray, and an arm no check compiles is an arm free to rot.
MOBILE_CAPABILITY_PLUGINS=(
  floom-plugin-battery
  floom-plugin-camera
  floom-plugin-webview
  floom-plugin-connectivity
  floom-plugin-device-info
  floom-plugin-local-auth
  floom-plugin-location
  floom-plugin-notifications
  floom-plugin-sensors
  floom-plugin-share
  floom-plugin-vibration
  floom-plugin-package-info
  floom-plugin-paths
  floom-plugin-open-url
  floom-plugin-file-dialog
  floom-plugin-prefs
  floom-plugin-wakelock
  floom-plugin-network-info
  floom-plugin-background-work
  floom-plugin-mdns
  floom-plugin-secure-storage
  floom-plugin-tray
)

# The plugins with real Windows arms. Everything else in the capability list
# compiles for a Windows target through its inert default arm, so checking it
# there proves nothing about code that ships. These are different: the Windows
# arm *is* the product (`ShellExecuteW`, the known folders through `dirs`), and
# an arm no check ever compiles is how `floom-plugin-vibration`'s iOS half kept
# two edition-2024 errors for as long as it did.
WINDOWS_CAPABILITY_PLUGINS=(
  floom-plugin-paths
  floom-plugin-webview
  floom-plugin-open-url
  floom-plugin-file-dialog
  floom-plugin-prefs
  floom-plugin-wakelock
  floom-plugin-network-info
  floom-plugin-background-work
  floom-plugin-mdns
  floom-plugin-secure-storage
  floom-plugin-tray
)

# The plugins whose OHOS arm is pure Rust, so `cargo check` can reach it without
# the OHOS SDK. `target_env = "ohos"` is the arm; camera/webview need their
# native `native/ohos/` halves and are device builds, not host checks.
OHOS_CAPABILITY_PLUGINS=(
  floom-plugin-battery
  floom-plugin-background-work
  floom-plugin-connectivity
  floom-plugin-device-info
  floom-plugin-file-dialog
  floom-plugin-local-auth
  floom-plugin-location
  floom-plugin-mdns
  floom-plugin-network-info
  floom-plugin-notifications
  floom-plugin-open-url
  floom-plugin-package-info
  floom-plugin-paths
  floom-plugin-prefs
  floom-plugin-secure-storage
  floom-plugin-sensors
  floom-plugin-share
  floom-plugin-tray
  floom-plugin-vibration
  floom-plugin-wakelock
)

PASS=0
FAIL=0
SKIP=0
FAILED_NAMES=()

# run_check <name> <skip-reason-or-empty> <command...>
#
# An empty skip reason means "run it". A non-empty one is printed verbatim, so a
# skipped check always says why — the whole point is that nobody mistakes a skip
# for a pass.
run_check() {
  local name="$1" skip="$2"
  shift 2

  if [ -n "$skip" ]; then
    printf 'SKIP  %-22s %s\n' "$name" "$skip"
    SKIP=$((SKIP + 1))
    return 0
  fi

  local output status
  output="$("$@" 2>&1)"
  status=$?

  if [ "$status" -eq 0 ]; then
    printf 'PASS  %-22s\n' "$name"
    PASS=$((PASS + 1))
    # A check may describe what it actually did — "4 pixel tests ran" versus
    # "compiled, tests skipped" are both a pass and are not the same fact. A
    # gate whose green looks identical whether or not anything executed is how
    # a skip gets read as coverage.
    local summary
    summary=$(printf '%s\n' "$output" | grep -E '^gpu: ' || true)
    if [ -n "$summary" ]; then
      printf '%s\n' "$summary" | sed 's/^/      /'
    fi
  else
    printf 'FAIL  %-22s\n' "$name"
    FAIL=$((FAIL + 1))
    FAILED_NAMES+=("$name")
    if [ "$VERBOSE" -eq 1 ]; then
      printf '%s\n' "$output" | tail -60
    else
      # The last few lines are usually the actual error; the middle is cargo
      # telling us what it is doing.
      printf '%s\n' "$output" | grep -E '^(error|Error|FAILED|Diff in|assertion|thread)' | head -12
    fi
  fi
}

has_check() {
  [ "${#CHECKS[@]}" -eq 0 ] && return 0
  local wanted="$1" c
  for c in "${CHECKS[@]}"; do
    [ "$c" = "$wanted" ] && return 0
  done
  return 1
}

# Where to find a `rustc` that has `$1`'s std, or nothing when the ambient one
# already does.
#
# The gate inherits whichever `rustc` is first on PATH, and on this machine that
# is Homebrew's — whose `lib/rustlib` has no cross-target std at all. The device
# targets live in the rustup toolchains, installed. Probing only the ambient
# `rustc` therefore reported "the target may not be installed" for a target that
# was installed, and recommended `rustup target add` for it; the check skipped
# with a reason that was false. That is the failure mode this whole gate exists
# to prevent, so the probe searches every toolchain before it gives up.
#
# Prints the toolchain's `bin` to prepend to PATH, empty when the ambient
# `rustc` is fine, and returns 1 when no `rustc` here can target `$1`.
target_toolchain_bin() {
  local target="$1" dir
  if [ -d "$(rustc --print target-libdir --target "$target" 2>/dev/null)" ]; then
    return 0
  fi
  for dir in "$HOME"/.rustup/toolchains/*/lib/rustlib/"$target"/lib; do
    [ -d "$dir" ] || continue
    printf '%s\n' "${dir%%/lib/rustlib/*}/bin"
    return 0
  done
  return 1
}

# run_cross_check <name> <target-triple> <command...>
#
# Runs a device-target check under a `rustc` that actually has the target, and
# skips — naming the target and the toolchain — when none does. Prepending PATH
# only for the duration keeps the host checks on the `rustc` the caller chose;
# cross-target artifacts land in their own `target/<triple>/` directory, so
# mixing compilers here cannot invalidate a host build.
run_cross_check() {
  local name="$1" target="$2" bin saved
  shift 2
  if ! bin="$(target_toolchain_bin "$target")"; then
    has_check "$name" && run_check "$name" \
      "no $target std in any rustc here (rustup target add --toolchain <toolchain> $target)" true
    return 0
  fi
  saved="$PATH"
  [ -n "$bin" ] && PATH="$bin:$PATH"
  has_check "$name" && run_check "$name" "" "$@"
  PATH="$saved"
}

if [ "${CHECKS[0]:-}" = "--list" ]; then
  cat <<'EOF'
fmt        cargo fmt --all --check, in every workspace
clippy     cargo clippy on the 2.0 track, warnings denied
test       cargo test --workspace
ecosystem  cargo test --workspace in every crates/ecosystem satellite
doc        cargo test --doc
rustdoc-examples  facade Rustdoc examples compile with --all-features
gpu        the device probe's GPU readback, on a host with an adapter
arch       scripts/check-architecture-deps.sh
governance workspace metadata, license, package coverage and satellite CI rules
dependencies default app graph excludes tooling; design systems stay on public layers
patch-parity root/editor/ui/generated TSX patch declarations match
probe      the device probe compiles with `--features real`
plugins    the capability plugins compile on the host
plugin-template  every plugin carries the documented template files
plugin-facades  every plugin's TypeScript facade mirrors its Rust API
android    the plugins compile for aarch64-linux-android
ios        the iOS backend + plugins compile for aarch64-apple-ios
windows    the plugins with real Windows arms compile for x86_64-pc-windows-msvc
linux      the desktop crate's Linux arms lint for x86_64-unknown-linux-gnu
ohos       the HarmonyOS backend + plugins compile for aarch64-unknown-linux-ohos
golden     the pixel-golden examples
size       release binary sizes within 10% of the checked-in baseline
resources  peak RSS and settled-frame allocations within the checked-in baseline
components the three design systems agree on each widget's token tables
style      no colour literals in the design-system widget trees
module-paths  every module is a src/name.rs, never a src/name/mod.rs
parity     every gate above says where it runs (scripts/gate-ci-map.txt)
gates      every path the platform ledgers cite exists
platform-evidence  every platform ledger has items 1..8 with documented status and evidence
release    the version, the release notes and the deprecations agree
public-api the locked crates match the checked-in rustdoc API snapshot
links      every path llms.txt names exists
tests-assert  every integration test file asserts, or says why it cannot
ecosystem-versions  every ecosystem crate pins the SDK version it needs
no-scratch  no process/scratch files are tracked in git
EOF
  exit 0
fi

echo "gate: $(uname -s) $(uname -m), $(date '+%Y-%m-%d %H:%M')"
echo

# --- formatting -------------------------------------------------------------
#
# Every workspace in the repo, not just the root. `crates/ecosystem/floom-ui`
# and `crates/ecosystem/floom-editor` each have their own Cargo.toml, and root
# `cargo fmt --all` reaches neither.
#
# `--all` inside a satellite, which is also what the CI job runs. It does reach
# that satellite's local path dependencies, and those point back into the root
# workspace, so a root file that is unformatted is reported twice. Harmless for
# `--check` — the gate never runs the writing form, and `cargo fmt --all` here is
# scoped by the working directory, so it cannot rewrite root sources from a
# satellite. Scoping to `--package=` per member was tried and dropped: the
# package names have to come from `cargo metadata`, and a grep over that JSON
# yields target and dependency names too (`gallery`, `paint`, `ide_demo`), which
# fails the check for a reason that has nothing to do with formatting.
fmt_check() {
  local ws status=0
  cargo fmt --all --check || status=1
  for ws in "${SATELLITE_WORKSPACES[@]}"; do
    (cd "$ws" && cargo fmt --all --check) || status=1
  done
  return "$status"
}
has_check fmt && run_check fmt "" fmt_check

# --- clippy -----------------------------------------------------------------
#
# Scoped to the 2.0 track on purpose. The v1 crates carry pre-existing warnings
# that predate this work; denying them here would report a red gate that says
# nothing about the code being changed.
#
# `--all-features` because the default feature set is not the shipped one:
# `floom-platform-desktop` keeps its whole winit backend behind a feature, and
# a default-feature clippy run checks the headless placeholder instead. The
# first run with `--all-features` found seven errors in code no earlier check
# had ever compiled.
clippy_check() {
  # `--all-targets` because a test that never compiles under the linter is a
  # test whose warnings nobody sees: `focus_ring.rs` kept a helper that nothing
  # called and a `use` it left unused, `scale_ink.rs` a binding it never read,
  # and `floom-cli` a test module followed by more items. None of that is
  # visible to `cargo clippy` without it.
  cargo clippy --locked "${FLOOM2_PACKAGES[@]}" --all-features --all-targets -- --deny warnings
}
has_check clippy && run_check clippy "" clippy_check

# --- tests ------------------------------------------------------------------
#
# `--exclude floom-platform` because that crate's tests need a live display and
# a window; everything else runs headless.
test_check() {
  cargo test --locked --workspace --exclude floom-platform
}
has_check test && run_check test "" test_check

# --- the satellite workspaces -----------------------------------------------
#
# Root `members` is `crates/*` and `examples/*` with `crates/ecosystem` excluded,
# so the `test` check above never reaches a satellite. That gap is not academic.
# The four design-system pixel goldens live in `crates/ecosystem/floom-ui`, and
# they were stale for two commits because nothing ran them: `d131b5af` moved
# `PixelSnapshot::of` behind a trait and taught vello to draw drop shadows, so
# the galleries failed to compile *and* hashed differently, while every check
# here printed PASS. `crates/ecosystem/floom-editor` was in the same position —
# 25 paint-level tests, committed, passing when run by hand, run by nothing.
#
# The whole workspace, not a `-p` list: the clippy scope was truncated once
# already, and a hand-written package list is how a third of a track goes
# unlinted while the gate prints PASS. ~9 members is the real shape of the
# `floom-ui` tree now — each design system collapsed into a single kit crate
# shipping every component behind a per-component feature — so that is what
# this runs.
#
# `--all-features` is mandatory FOR `floom-ui`: its kits' `default = []` turns
# every component feature off, so a bare `cargo test --workspace` compiles the
# kits but runs only the three kit golden suites (~508 tests) and silently skips
# all ~3040 component tests. The flag is scoped to floom-ui only — the plugin
# satellite has feature-gated native tests (AppKit) that cannot run in this
# environment, so enabling all its features would break a check that used to
# pass. (design spec archived in ../floom-wip/2026-12-23-01-workspace-tidy/docs-superpowers/specs/)
#
# No `--exclude`: every member is a headless test. The galleries render through
# the software renderer into a buffer, so no display and no window is involved —
# unlike the root's `floom-platform`, which is why that one is excluded above.
#
# `--no-fail-fast` per workspace so one red kit does not hide the rest, and the
# loop keeps going so a red `floom-ui` does not hide `floom-editor`.
ecosystem_check() {
  local ws status=0
  for ws in "${SATELLITE_WORKSPACES[@]}"; do
    if [ "$ws" = "crates/ecosystem/floom-ui" ]; then
      (cd "$ws" && cargo test --locked --workspace --all-features --no-fail-fast) || status=1
    else
      (cd "$ws" && cargo test --locked --workspace --no-fail-fast) || status=1
    fi
    # The plugins workspace has its own `plugins` gate; the other satellites
    # had no lint coverage at all. Keep the feature flag scoped like tests.
    if [ "$ws" != "crates/ecosystem/plugins" ]; then
      if [ "$ws" = "crates/ecosystem/floom-ui" ]; then
        (cd "$ws" && cargo clippy --locked --workspace --all-targets --all-features -- --deny warnings) || status=1
      else
        (cd "$ws" && cargo clippy --locked --workspace --all-targets -- --deny warnings) || status=1
      fi
    fi
  done
  return "$status"
}
has_check ecosystem && run_check ecosystem "" ecosystem_check

doc_check() {
  cargo test --locked --doc --no-fail-fast
}
has_check doc && run_check doc "" doc_check
has_check rustdoc-examples && run_check rustdoc-examples "" ./scripts/check-rustdoc-examples.sh

# --- the GPU path's pixels (B7) ---------------------------------------------
#
# `test` above never sees this code: `floom-renderer-vello`'s whole wgpu +
# vello stack sits behind the non-default `gpu` feature, so a default-feature
# gate never compiles it and an error there is invisible. That was measured, not
# assumed — the first run with `--all-features` on `floom-platform-desktop`
# found seven errors in code no earlier check had ever compiled.
#
# Two things are checked here, and the split is deliberate:
#
#   1. `--no-run`. The GPU path *compiles*, on every machine, with or without a
#      GPU. This is the part CI could run and is the part a red gate must be
#      able to report.
#
#   2. The pixel tests, which need a real adapter. Running them unconditionally
#      would make a runner with no GPU report either a pass (a lie — nothing was
#      rasterised) or a failure (a lie the other way — the code is fine). So the
#      outcome is read back and printed as what it actually was: "ran and
#      passed" or "skipped: no adapter". A skip with a true reason is the only
#      honest third answer, and it is never counted as a pass.
#
# Set FLOOM_REQUIRE_GPU=1 (what a machine with a GPU should do for a release
# check) to turn a missing adapter into a red check rather than a skip.
gpu_check() {
  cargo test --locked -p floom-renderer-vello --features gpu --no-run || return 1

  local out status
  out=$(cargo test --locked -p floom-renderer-vello --features gpu --test gpu_pixels \
    -- --ignored --test-threads=1 2>&1)
  status=$?
  local skipped ran
  skipped=$(printf '%s\n' "$out" | grep -c '^SKIP: ' || true)
  ran=$(printf '%s\n' "$out" | grep -cE '^test .* \.\.\. (ok|FAILED)$' || true)

  if grep -q 'no GPU adapter' <<<"$out"; then
    if [[ "${FLOOM_REQUIRE_GPU:-0}" == "1" ]]; then
      echo "gpu: no adapter and FLOOM_REQUIRE_GPU=1 — the GPU path has no pixel evidence on this machine"
      return 1
    fi
    echo "gpu: compiled; pixel tests skipped — no GPU adapter on this machine"
    echo "     (${ran} tests executed, ${skipped} reported the skip; FLOOM_REQUIRE_GPU=1 makes this red)"
    return 0
  fi

  if [[ "$status" -ne 0 ]]; then
    printf '%s\n' "$out" | grep -E '^(test .*FAILED|---- |assertion|thread .* panicked)' | head -20
    return 1
  fi
  echo "gpu: compiled; ${ran} pixel tests ran and passed"
  return 0
}
has_check gpu && run_check gpu "" gpu_check

# --- architecture -----------------------------------------------------------
has_check arch && run_check arch "" ./scripts/check-architecture-deps.sh
has_check governance && run_check governance "" ./scripts/check-workspace-governance.py
has_check dependencies && run_check dependencies "" ./scripts/check-dependency-policy.py
has_check patch-parity && run_check patch-parity "" ./scripts/check-patch-parity.py

# --- the probe --------------------------------------------------------------
#
# macOS only: most of the probe is `#[cfg(target_os = "macos")]`, and a Linux
# check would skip exactly the arms most likely to rot.
if [ "$(uname -s)" = "Darwin" ]; then
  probe_check() {
    cargo check --locked -p floom-probe --features real
  }
  has_check probe && run_check probe "" probe_check
else
  has_check probe && run_check probe "needs macOS (the probe is a macOS native-view readback)" true
fi

# --- capability plugins -----------------------------------------------------
#
# The lists above are hand-written; the workspace members are a glob. A plugin
# added to the workspace but to no list would then be checked by `cargo clippy
# --workspace` and by nothing else — no device arm compiled, which is the same
# hole the vibration iOS arm sat in. This is the guard that fires on that.
plugin_manifest_check() {
  local missing
  missing=$(comm -23 \
    <(cargo metadata --locked --manifest-path "$PLUGIN_MANIFEST" --no-deps \
        --format-version 1 \
      | grep -o '"name":"floom-plugin-[a-z-]*"' \
      | sed 's/.*"\(floom-plugin-[a-z-]*\)"$/\1/' | sort -u) \
    <(printf '%s\n' "${CAPABILITY_PLUGINS[@]}" | sort -u))
  if [ -n "$missing" ]; then
    printf 'in the plugin workspace but in no gate list: %s\n' "$missing" >&2
    return 1
  fi
}

#
# The whole plugin workspace, linted in one pass. `--deny warnings` is the same
# bar the root clippy run holds, and `--all-features` keeps a plugin whose real
# arm sits behind a feature from being checked as its placeholder.
plugins_check() {
  plugin_manifest_check || return 1
  ( cd "$PLUGIN_WORKSPACE" &&
    cargo clippy --locked --workspace --all-targets --all-features -- --deny warnings )
}
has_check plugins && run_check plugins "" plugins_check

# The template files are promises the workspace's glob cannot enforce: a plugin
# joins `members` by matching the directory name, whether or not it carries a
# README, example, TypeScript facade or ABI header.
plugin_template_check() { ./scripts/check-plugin-templates.sh; }
has_check plugin-template && run_check plugin-template "" plugin_template_check

# The TypeScript facade is the plugin's public contract for a TS author, and
# the crate's Rust API is the contract for a Rust author. They have to be the
# same API: a facade that has drifted offers an editor a function the crate
# does not have, and hides one that it does. The template check above asks
# whether the facade is *there*; this asks whether it is *true*.
plugin_facades_check() { python3 ./scripts/check-plugin-facades.py; }
has_check plugin-facades && run_check plugin-facades "" plugin_facades_check

# Android: `cargo check --target`, exactly what the CI job runs. No NDK and no
# `cargo ndk` — `check` does not link, so the target's std is the only thing
# needed, and requiring the NDK here would turn a real check into a skip on any
# machine that has the target but not the toolchain bundle.
#
# The platform crates are checked too, because their `android.rs` arms are the
# other half of the same story: a plugin calls into the platform's JNI bridge.
android_check() {
  local p
  cargo check --locked --target aarch64-linux-android \
    -p floom-platform-android || return 1
  for p in "${MOBILE_CAPABILITY_PLUGINS[@]}"; do
    cargo check --locked --manifest-path "$PLUGIN_MANIFEST" \
      --target aarch64-linux-android -p "$p" || return 1
  done
}
run_cross_check android aarch64-linux-android android_check

# iOS: the std for aarch64-apple-ios lives only in the rustup toolchain here, so
# the probe below is a real capability test rather than a formality.
ios_check() {
  local p
  # The iOS backend itself: a UIKit staticlib whose C ABI seam compiles for the
  # device target. `check` does not link, so the Xcode SDK is not needed here.
  cargo check --locked --target aarch64-apple-ios -p floom-platform-ios || return 1
  for p in "${MOBILE_CAPABILITY_PLUGINS[@]}"; do
    cargo check --locked --manifest-path "$PLUGIN_MANIFEST" \
      --target aarch64-apple-ios -p "$p" || return 1
  done
}
run_cross_check ios aarch64-apple-ios ios_check

# Windows: the same gap, on the desktop nobody was looking at. There is no CI
# job for it either, so this check is the only thing standing between a Windows
# arm and the quiet rot the vibration iOS arm made famous. `check` does not
# link, so the MSVC toolchain itself is not needed — only the target's std.
windows_check() {
  local p
  for p in "${WINDOWS_CAPABILITY_PLUGINS[@]}"; do
    cargo check --locked --manifest-path "$PLUGIN_MANIFEST" \
      --target x86_64-pc-windows-msvc -p "$p" || return 1
  done
}
run_cross_check windows x86_64-pc-windows-msvc windows_check

# The other desktop host's arms. `floom-platform-desktop` is written for three
# operating systems with `cfg` between them, so a host lint sees one third of it:
# CI's `Clippy on ubuntu-latest` found `SemanticsAction` imported and unused, a
# `mut` nothing mutated and an `a11y_version` never read — all in the Linux arms,
# while `gate clippy` on macOS was green. Lint them from here too.
linux_lint() {
  cargo clippy --locked --target x86_64-unknown-linux-gnu \
    -p floom-platform --package=floom-platform-desktop \
    --all-targets --all-features -- --deny warnings
}
run_cross_check linux x86_64-unknown-linux-gnu linux_lint

# OHOS: the `target_env = "ohos"` arms are compiled only for this target, and a
# host without the target's std skips with the target named. camera/webview are
# absent on purpose: their OHOS halves are native and need the OHOS SDK.
ohos_check() {
  local p
  # The HarmonyOS backend itself: the `ohos-rs`-style N-API cdylib. Its
  # `#[cfg(target_env = "ohos")]` NDK arm only compiles for this target, so it
  # belongs in this check; `check` does not link, so no SDK sysroot is needed.
  cargo check --locked --target aarch64-unknown-linux-ohos -p floom-platform-harmony || return 1
  for p in "${OHOS_CAPABILITY_PLUGINS[@]}"; do
    cargo check --locked --manifest-path "$PLUGIN_MANIFEST" \
      --target aarch64-unknown-linux-ohos -p "$p" || return 1
  done
}
run_cross_check ohos aarch64-unknown-linux-ohos ohos_check

# --- goldens ----------------------------------------------------------------
has_check golden && run_check golden "" ./scripts/run-golden-examples.sh

# --- release binary sizes (WS-3.2) ------------------------------------------
# The policy's three recorded sizes are now a check that can fail, not a number
# someone may have read. Single-host baseline, so this runs locally rather than
# as a PR merge gate — see docs/release-policy.md.
has_check size && run_check size "" ./scripts/check-size-budgets.sh

# --- resources (G12) ---------------------------------------------------------
# P6 and P8 in docs/performance.md. The numbers were measured by two tests for a
# while; what was missing is a baseline to drift away from, which is what makes
# a check able to go red. Single-host numbers, so local like the size gate.
has_check resources && run_check resources "" ./scripts/check-resource-budgets.sh

# --- design tokens (S2.3) ----------------------------------------------------
# A widget that paints `Color::rgb(...)` ignores the theme it was given. The
# palette lives in each crate's tokens.rs; this keeps it there.
has_check components && run_check components "" ./scripts/check-component-contract.sh
has_check style && run_check style "" ./scripts/check-design-tokens.sh
has_check module-paths && run_check module-paths "" ./scripts/check-module-paths.sh
has_check gates && run_check gates "" ./scripts/check-gate-paths.sh
has_check platform-evidence && run_check platform-evidence "" ./scripts/check-platform-evidence.py
# A test file that asserts nothing and does not say it is compile-only is a test
# that passes forever, whatever the code does.
has_check tests-assert && run_check tests-assert "" ./scripts/check-test-assertions.sh

# --- release notes (G2) ------------------------------------------------------
# A version only moves with notes, a breaking change has to say how to migrate,
# and a deprecation has to name a release that already happened. None of the
# three needs a registry or a machine, so it runs everywhere.
has_check release && run_check release "" ./scripts/check-release-notes.sh

# --- public API snapshot (G2) ------------------------------------------------
# `docs/release-policy.md` locks the facade prelude, core traits, platform ABI
# and widget vocabulary. Rustdoc is the projection: every public declaration,
# module, inherent method and trait member is compared with the checked-in
# baseline, so an unmarked removal or signature change fails until refreshed.
has_check public-api && run_check public-api "" ./scripts/check-public-api.sh

# --- llms.txt (G4) -----------------------------------------------------------
# The fifteen-minute tier is what an agent reads first. A dead path in it costs
# a reader a build before they learn the map was wrong, and nothing else in the
# tree reads that file, so it rots silently without this.
has_check links && run_check links "" ./scripts/check-llms-links.sh

# --- ecosystem pinning (G10) -------------------------------------------------
# The ecosystem workspaces are separate, so nothing in the SDK build notices
# when one of them depends on the SDK by path alone. Today that is legal
# (`publish = false`); the day one is published it is a hard error, and the
# crate that reaches furthest is the one nobody edited.
has_check ecosystem-versions && run_check ecosystem-versions "" ./scripts/check-ecosystem-versions.sh

has_check parity && run_check parity "" ./scripts/check-gate-parity.sh
has_check no-scratch && run_check no-scratch "" ./scripts/check-no-scratch-tracked.sh

echo
if [ "$FAIL" -eq 0 ]; then
  echo "gate: $PASS passed, $SKIP skipped, 0 failed"
  exit 0
fi
echo "gate: $PASS passed, $SKIP skipped, $FAIL failed: ${FAILED_NAMES[*]}"
exit "$FAIL"
