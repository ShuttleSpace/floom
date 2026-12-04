// SPDX-License-Identifier: MIT
//! The `floom create --style tsx` starter is a real app: the parser must accept
//! it, or the scaffold would hand every new project a file that does not build.

const APP_TSX: &str = include_str!("../../../app/floom-cli/src/templates/app_tsx.tsx");

#[test]
fn create_tsx_starter_parses() {
    let source = APP_TSX.replace("{{TITLE}}", "demo");
    let document = floom_tsx::compile(&source).expect("the scaffolded app.tsx must parse");
    // Parsing alone is not the promise: a document with no nodes builds and shows
    // an empty window, so the starter would still be broken.
    assert!(
        !document.nodes.is_empty(),
        "the scaffolded app.tsx compiled to an empty document"
    );
}
