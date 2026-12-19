# Component Gallery API

`floom-gallery` is an L8 development-tool crate (not part of the facade default
graph). It exposes a reusable preview host, fixture catalog, snapshots and a
loopback server.

## Catalog and fixtures

- `catalog() -> &'static [ComponentDescriptor]` returns the built-in six
  representative entries: `button`, `text`, `text-input`, `checkbox`, `card`,
  `list`. `catalog_ids()` lists their stable ids.
- A `ComponentDescriptor` carries `id`, `name`, `category`, `description`,
  `viewport`, editable `controls`, `source`, `api_docs`, and `build(values,
  design_system) -> Box<dyn WidgetAny>`. Builders mount real Material /
  Cupertino / Fluent widgets through `MultiTheme::pinned`; no fake widget is
  used.
- `ControlSpec` / `ControlKind::{Text, Toggle, Choice}` define editable
  properties. `PreviewValues` is a validated key/value set (`default_values()`
  on a descriptor produces defaults).

## PreviewHost

`PreviewHost::new()` selects the first entry with defaults. It supports
`select`, `select_index`, `set_property`, `reset_properties`,
`set_theme`, `set_design_system`, `set_renderer`, `set_scale`,
`set_deterministic_fonts`, and `render() -> Result<PreviewFrame,
GalleryError>`. `PreviewHost::render_id(id, env)` is a one-shot render and
`render_with(id, env, &overrides)` validates overrides against the schema.

- Environment: `ThemeMode::{Light, Dark}`, `DesignSystemChoice::{Material,
Cupertino, Fluent}`, `PreviewRenderer::{Software, Web}`, finite `scale`
  (0.25..=4.0), `deterministic_fonts` (default true; registers bundled Ahem
  before layout).
- Invalid ids, control keys/values, scales or renderers return explicit
  `GalleryError` variants; nothing is clamped silently.

## PreviewFrame and goldens

`PreviewFrame` contains physical RGBA pixels, dimensions, `pixel_hash`,
`scene` and `semantics` snapshots (`SceneSnapshot` / `SemanticsSnapshot`),
`capabilities` (shadows, filters, backdrop filters, shaders), and `diagnostics`.
Unsupported GPU/platform effects are listed as unsupported and never
approximated. `png()` and `export_png(path)` use the existing snapshot PNG
encoder. The integration tests commit `snapshots/gallery-*.png` and compare
through `floom_snapshot::assert_pixels`; run with `UPDATE_SNAPSHOTS=1` only
when intentionally refreshing a golden.

## Standalone server and binary

`server::GalleryServer::start(port)` binds loopback (`127.0.0.1`; port `0`
chooses a free port) and serves:

- `GET /` or `/index.html` — embedded HTML/CSS/JS frontend with component
  search, editable controls, theme/design-system/renderer/scale/deterministic
  controls, live PNG preview, download, source/API link and diagnostics.
- `GET /api/catalog` — JSON catalog.
- `GET /api/render?id=...&theme=...&design_system=...&renderer=...&scale=...&deterministic=0|1`
  — PNG response with `X-Floom-*` dimension, snapshot hash, capability and
  diagnostic headers. Unknown/invalid input returns HTTP 400.

`floom-gallery` binary: `--port N`, `--list`, or `--render <id> --out path`
with `--theme`, `--design-system`/`--ds`, `--renderer`, `--scale`,
`--system-fonts` (disables deterministic Ahem), `--deterministic`.

## Evidence and limits

The six fixtures render real ink and have software/web parity and
property/theme/design-system/scale-change tests; the server has a loopback HTTP
test covering UI, catalog, PNG headers/bytes, and 400/404. The frontend is
served and its HTTP contract is tested, but browser DOM events were not driven
by an automated browser engine in this phase. Web preview pixels use the CPU
path; wasm canvas interaction is separate from this headless rendering proof.
Input hardware, native IME views, windowing and custom GPU shaders are outside
the gallery preview and are reported in diagnostics.
