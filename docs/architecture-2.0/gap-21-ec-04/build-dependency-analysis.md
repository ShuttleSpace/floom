# EC-04 — Build-dependency Analysis

## 1. Method

Inputs are the four read-only D-03 `cargo metadata --locked` graphs and the lockfiles whose hashes are recorded in `raw/baseline.json`.

Two counts are kept separate:
- **Manifest-declared build edges:** dependency entries with `kind = "build"` in each package manifest as reported by metadata, including target qualifiers.
- **Resolved build edges:** edges in `resolve.nodes` whose `dep_kinds` includes `kind = "build"`. These describe relationships present in the locked resolution graph.

A small difference between the two is expected: a manifest-declared build dependency can be filtered out of a particular locked feature/target resolution. In Root, for example, 30 manifest-declared edges vs 28 resolved edges reflects `objc-sys -> cc` and `smithay-client-toolkit -> pkg-config` appearing in manifest declarations but not as resolved build edges in this metadata graph. Declared edges are not discarded; both inventories are recorded in `raw/build-dependency-inventory.json`.

The **build-dependency closure** used here is a static reachability set: start from all resolved build-dependency target package IDs and follow resolved edges whose `dep_kinds` include non-dev kinds (`None` or `build`). It is an over-approximation of packages that *could* be built for the build graph, not a record of packages actually compiled in a particular build.

## 2. Per-workspace counts

| Workspace | Metadata packages | Workspace members | Manifest-declared build edges | Resolved build edges | Resolver unique build targets | Closure packages | Closure with build script | Closure with proc macro |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| Root | 497 | 51 | 30 | 28 | 13 | 61 | 16 | 4 |
| `floom-ui` | 133 | 9 | 3 | 3 | 3 | 3 | 0 | 0 |
| `floom-editor` | 378 | 4 | 23 | 21 | 11 | 67 | 16 | 5 |
| `floom-plugins` | 271 | 22 | 36 | 35 | 8 | 20 | 3 | 1 |
| **Total** | — | — | **92** | **87** | — | — | — | — |

Workspace-member build-dependency edges: 22 in `floom-plugins` (one per plugin member) and 0 in the other three workspaces. Resolver unique-target counts are per workspace and are not additive because packages overlap across workspaces.

## 3. Observed build-dependency categories

The build edges connect to familiar build-time helper packages and proc macros in the locked graphs, including `cc`, `pkg-config`, `autocfg`, `version_check`, `rustc_version`-style compiler probes, code-generation helpers, and platform support crates. Presence in the graph only establishes potential build-time involvement:
- It does not prove which target-specific edge is active.
- It does not prove a build script or proc macro actually executes on the host or another target.
- It does not establish what a helper package does when invoked.

The full edge lists (source package/version, request requirement/target where present, resolved dependency package/version/source, and workspace-member flag) are in `raw/build-dependency-inventory.json`.

## 4. Limits and evidence boundaries

- Metadata is a static lock-resolution snapshot; no dependency update, resolution change, or network fetch was performed.
- Closure counts are reachability counts and include packages that may be inactive for the selected host target. They are not the set of packages observed in `raw/build-results.json`.
- Proc-macro membership does not prove proc-macro invocation.
- The inventory records what the four locked graphs declare and resolve; it does not evaluate code correctness, maliciousness, or security of any dependency.
- No source, manifest, lockfile, or vendor tree was modified.
