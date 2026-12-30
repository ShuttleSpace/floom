// compile-only: the aliases either resolve in a user's crate or they do not,
// and a missing one is a build error rather than a wrong value.
// Every root-workspace library crate is reachable as floom::<short name>.
// Default-feature aliases (must always resolve):
use floom::accessibility as _;
use floom::animation as _;
use floom::app as _;
use floom::core as _;
use floom::dsl as _;
use floom::inspector as _;
use floom::layout as _;
use floom::native as _;
use floom::native_ffi as _;
use floom::renderer as _;
use floom::runtime_core as _;
use floom::scene as _;
use floom::signal as _;
use floom::style as _;
use floom::text as _;
use floom::types as _;
use floom::r#virtual as _;
use floom::widgets as _;
use floom::widgets_data as _;

#[cfg(feature = "editor")]
use floom::editor as _;

#[cfg(feature = "editor")]
#[test]
fn editor_feature_exposes_public_api_paths() {
    use floom::editor::{
        core::xi_rope::Rope, Document, Editor, EditorState, EditorStyle, SimpleStyling, Styling,
        TextDocument, TextEditor,
    };

    fn assert_document<T: Document>() {}
    fn assert_styling<T: Styling>() {}

    assert_document::<TextDocument>();
    assert_styling::<SimpleStyling>();
    let _ = (
        std::any::type_name::<Rope>(),
        std::any::type_name::<TextEditor>(),
        std::any::type_name::<Editor>(),
        std::any::type_name::<EditorState>(),
        std::any::type_name::<EditorStyle>(),
    );
}

#[cfg(feature = "tsx")]
#[test]
fn tsx_feature_exposes_public_compile_api() {
    let _: fn(&str) -> floom::tsx::Result<floom::dsl::ui_ir::UiDocument> = floom::tsx::compile;
    let _: fn(&std::path::Path) -> floom::tsx::Result<floom::dsl::ui_ir::UiDocument> =
        floom::tsx::compile_file;
    let _: fn(&[std::path::PathBuf]) -> floom::tsx::Result<floom::dsl::ui_ir::UiDocument> =
        floom::tsx::compile_project;
}

#[test]
fn default_short_aliases_resolve() {
    // The two merged modules still expose both their hand-written API and the crate.
    let _ = floom::platform::require;
    let _: Option<floom::platform::WindowConfig> = None;
    let _: Option<floom::core::Axis> = None;
}

#[cfg(feature = "full")]
#[test]
fn full_short_aliases_resolve() {
    use floom::accuracy as _;
    use floom::snapshot as _;
    use floom::testkit as _;
    use floom::ui_events_winit as _;
}

// Feature-gated backend aliases: each mirrors its `dep:` entry in Cargo.toml.
// `--all-features` compiles this whole block, so no alias can silently rot.
#[cfg(feature = "tsx")]
use floom::tsx as _;
#[cfg(feature = "devtools")]
use floom::hot_reload as _;
#[cfg(feature = "mobile")]
use floom::platform_android as _;
#[cfg(feature = "desktop")]
use floom::platform_desktop as _;
#[cfg(feature = "embedded")]
use floom::platform_embedded as _;
#[cfg(feature = "harmony")]
use floom::platform_harmony as _;
#[cfg(feature = "ios")]
use floom::platform_ios as _;
#[cfg(feature = "tui")]
use floom::platform_tui as _;
#[cfg(feature = "web")]
use floom::platform_web as _;
#[cfg(feature = "renderer-software")]
use floom::renderer_software as _;
#[cfg(feature = "tui")]
use floom::renderer_tui as _;
#[cfg(feature = "renderer-gpu")]
use floom::renderer_vello as _;
#[cfg(feature = "web")]
use floom::renderer_web as _;
