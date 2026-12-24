# Scripts

`scripts/gate.sh` (or `just gate`) is the gate; `scripts/gate-ci-map.txt` says
where each check runs, enforced by `scripts/check-gate-parity.sh`
(`scripts/gate.sh --list` lists them).

- **Checks** (`check-*.sh` / `check-*.py`): one named gate each, called by `gate.sh`
  or directly. `check-no-scratch-tracked.sh` keeps `.work/`, `.superpowers/`,
  `.workbuddy/`, `.jj/`, `docs/superpowers/` and `.DS_Store` out of git.
- **Build / package**: `build.sh` (delegates to `build-apk.sh`, `ios-bundle.sh`),
  `android-manifest-merge.py`, `android-plugin-modules.py`.
- **Manual / device probes** (`manual/`): not in gate or CI — `probe-frame-budget.sh`,
  `probe-gpu-time.sh`, `desktop-smoke.sh`, `macos-smoke.sh`, `ios-smoke.sh`,
  `macos-gate/`. CI calls some of these smoke scripts by explicit path.
- **Generated reports**: `audit-workspace-graph.py` writes `../floom-wip/workspace-graph.json`
  (not in git); `run-golden-examples.sh` runs the pixel-golden examples.

Process state lives in gitignored `.work/` (or archived in `../floom-wip/`),
never in this directory.
