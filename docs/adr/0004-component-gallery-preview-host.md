# ADR 0004: Component Gallery previews real widgets through a reusable host

- Status: accepted
- Date: 2026-12-19
- Context: remediation Phase 5 component gallery

## Context

The repository has real Material, Cupertino and Fluent widgets, deterministic
test hosting (`floom-testkit`), scene/semantics/pixel snapshots
(`floom-snapshot`), and software and web presenters. The showcase contains
static sample pages but no reusable component fixture registry, live property
editing, preview host, PNG export, or golden regression coverage.

A gallery cannot use a zero-render stub or a second widget implementation:
previews must mount the same widget factories applications use, and results
must be explainable through scene, semantics and presenter capability evidence.
The gallery is a development tool and must stay out of ordinary application
default dependencies.

## Decision

- Add one L8 devtools crate, `floom-gallery`. It depends on existing core,
  platform, renderer, presenters, design-system kits, `floom-testkit`,
  `floom-snapshot` and `floom-core-theme`; it does not add a renderer,
  runtime, web framework or async runtime.
- `catalog::ComponentDescriptor` owns fixture metadata, editable control
  schema, logical viewport, deterministic defaults, API documentation link,
  source snippet and a private factory. `catalog()` is the built-in registry;
  adding a component is a descriptor plus its real fixture function.
- `PreviewHost` is the host adapter seam: selection, validated properties,
  theme/design system/renderer/scale/deterministic-font environment, and render
  calls. `render::render_entry` boots a real `AppRunner` and `WidgetHost`
  against either `SoftwarePresenter` or `WebPresenter`, applying Ahem before
  layout for deterministic fixtures when requested.
- Every `PreviewFrame` carries RGBA pixels, pixel/scene/semantics hashes,
  `RendererCapabilities` flags and diagnostics naming platform limits and
  unsupported effects. Effects are rejected/reported, never silently
  approximated.
- PNG export is the existing `floom_snapshot::encode_png`; goldens are the
  existing `assert_pixels` mechanism against committed `snapshots/*.png`.
- An optional loopback `GalleryServer` in the same crate serves the catalog,
  renders on demand, and embeds a dependency-free HTML/CSS/JS frontend for
  interactive preview, property editing, theme/design-system switching,
  renderer selection, scale/font controls, download and diagnostics. The
  standalone `floom-gallery` binary starts the server or renders a one-shot
  PNG/list; it is not part of the `floom` facade.
- Reuse existing `floom-inspector` standalone transport principles (loopback
  only, std TCP, no default graph impact) without changing its protocol.

## Consequences

The gallery has a real reusable seam and committed golden evidence for six
representative components. New component types remain opt-in through fixtures
and can be tested without a window. `floom-gallery` is registered as an L8
workspace member and covered by format/test/clippy CI lists; its dependencies
are all lower-layer or same-layer devtools crates, and the facade default graph
is unchanged. Browser DOM interaction still requires a real browser run and is
reported as unverified where automation only exercised HTTP and static
contracts.
