#!/usr/bin/env python3
"""Generate the showcase's gallery modules from the floom-ui satellite.

The gallery shows every component of the `floom-ui` satellite in all three of
its design systems, so it needs a path dependency on every kit crate and a
type alias for every component in each design system. Both lists are derived
from the satellite rather than written by hand: a component added to the
satellite should appear in the gallery without anyone editing a manifest.

Three files are generated:

    examples/floom-showcase/src/gallery/ds.rs            the per-design-system aliases
    examples/floom-showcase/src/gallery/props_sources.rs the props sources the tables parse

It also checks that `examples/floom-showcase/Cargo.toml` still depends on all
three kits with their `full` feature set; it does not write the manifest, which
belongs to the showcase application rather than to the gallery.

Run it from anywhere:

    python3 examples/floom-showcase/tools/gen.py

It is idempotent: running it twice changes nothing.
"""

from __future__ import annotations

import os
import re
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
REPO = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
SATELLITE = os.path.join(REPO, "crates", "ecosystem", "floom-ui", "crates")
PROPS_DIR = os.path.join(SATELLITE, "floom-core-theme", "src", "props")
SHOWCASE = os.path.join(REPO, "examples", "floom-showcase")
GALLERY = os.path.join(SHOWCASE, "src", "gallery")

DESIGN_SYSTEMS = ("material", "cupertino", "fluent")

# The design system's own prefix on a kit directory: `md-`, `cupertino-`,
# `fluent-`. The part after the prefix is the component's name.
PREFIX = {"material": "md-", "cupertino": "cupertino-", "fluent": "fluent-"}


def fail(message: str) -> "None":
    print(f"gen.py: {message}", file=sys.stderr)
    raise SystemExit(1)


def brace_block(source: str, open_brace: int) -> str:
    """The text between the brace at `open_brace` and its match."""
    depth = 0
    for index in range(open_brace, len(source)):
        char = source[index]
        if char == "{":
            depth += 1
        elif char == "}":
            depth -= 1
            if depth == 0:
                return source[open_brace : index + 1]
    return source[open_brace:]


def main_type(path: str) -> str:
    """The one public type in a kit crate a component is built from.

    A kit crate holds the component type and, usually, a companion `…Style`
    type. The component is the one whose `impl` block offers `with_theme` --
    the hook that gives a widget a specific theme -- so the scan looks for
    exactly that.
    """
    source = open(path, encoding="utf-8").read()
    found = []
    for match in re.finditer(r"impl\s+(\w+)\s*\{", source):
        if "pub fn with_theme" in brace_block(source, match.end() - 1):
            found.append(match.group(1))
    found = sorted(set(found))
    if len(found) != 1:
        fail(
            f"{path}: expected exactly one type with `with_theme`, found {found}"
        )
    return found[0]


def package_name(path: str) -> str:
    """The package name declared by a kit crate's manifest."""
    manifest = os.path.join(path, "Cargo.toml")
    for line in open(manifest, encoding="utf-8"):
        match = re.match(r'^name\s*=\s*"([^"]+)"', line.strip())
        if match:
            return match.group(1)
    fail(f"{manifest}: no package name")


def alias_name(component: str) -> str:
    """`text-field` -> `TextField`, `progress_linear` -> `ProgressLinear`."""
    return "".join(part.capitalize() for part in re.split(r"[-_]", component))


def parse_feature_names(path: str) -> list:
    """Component feature names declared in a merged kit's [features].

    Each feature equals a component key with `-` -> `_`. `full` and `default`
    are not components and are skipped.
    """
    text = open(path, encoding="utf-8").read()
    block = re.search(r"\[features\](.*?)(\n\[|\Z)", text, re.S)
    names = []
    if not block:
        return names
    for line in block.group(1).splitlines():
        m = re.match(r'\s*([A-Za-z0-9_]+)\s*=\s*\[', line)
        if m and m.group(1) not in ("full", "default"):
            names.append(m.group(1))
    return names


def scan_kits() -> dict:
    """Every kit crate of every design system, keyed by component name.

    After the feature-kit merge each design system is ONE crate
    (`floom-<system>`) whose [features] lists every component and whose
    component module lives at `src/widgets/<feat>.rs`. The component key keeps
    the satellite's `-` spelling (`text-field`); the merged feature uses `_`
    (`text_field`), and the gallery matches them up.
    """
    kits: dict = {}
    for system in DESIGN_SYSTEMS:
        kit_dir = os.path.join(SATELLITE, "floom-" + system)
        if not os.path.isdir(kit_dir):
            fail(f"no floom-{system} kit under {SATELLITE}")
        features = parse_feature_names(os.path.join(kit_dir, "Cargo.toml"))
        found = {}
        for feat in features:
            found[feat.replace("_", "-")] = {
                "feat": feat,
                "dir": kit_dir,
                "package": "floom-" + system,
            }
        kits[system] = found
    return kits


def rust_path(package: str) -> str:
    return package.replace("-", "_")


def write(path: str, text: str) -> None:
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "w", encoding="utf-8") as handle:
        handle.write(text)


def format_rust(path: str) -> None:
    """Format a generated Rust file, so regenerating leaves the tree clean.

    The generator writes long lines -- a component list, a `use` per crate --
    that rustfmt then breaks up. Without this pass, regenerating a file the
    generator wrote leaves `cargo fmt --check` failing on a diff nobody made.
    """
    result = subprocess.run(
        ["rustfmt", "--edition", "2024", path],
        capture_output=True,
        text=True,
        check=False,
    )
    if result.returncode != 0:
        print(f"warning: rustfmt could not format {path}: {result.stderr.strip()}")


def check_manifest(deps: list) -> None:
    """Fail when the showcase manifest has lost a kit dependency.

    The manifest is hand-written now (it belongs to the application, which has
    five other routes), but the gallery cannot be complete without every kit at
    `features = ["full"]`. Checking is cheaper than regenerating a file whose
    other half is not generated.
    """
    manifest = os.path.join(SHOWCASE, "Cargo.toml")
    with open(manifest, encoding="utf-8") as handle:
        source = handle.read()
    problems = []
    for package, _path in deps:
        line = re.search(rf"^{package} = (.*)$", source, re.MULTILINE)
        if line is None:
            problems.append(f"{package} is not in {manifest}")
        elif '"full"' not in line.group(1):
            problems.append(f"{package} does not turn on features = [\"full\"]")
    if problems:
        for problem in problems:
            print(f"gen.py: {problem}", file=sys.stderr)
        raise SystemExit(1)


def emit_ds_rs(kits: dict, components: list) -> None:
    lines = [
        "//! The per-design-system component types.",
        "//!",
        "//! Generated by examples/floom-showcase/tools/gen.py -- do not edit by hand.",
        "//!",
        "//! Each design system has its own type for the same component --",
        "//! `MdButton`, `CupertinoButton`, `FluentButton` -- with the same",
        "//! builder methods and the same entry point. Aliasing them under one",
        "//! name per design system lets a gallery page be written once.",
        "",
    ]
    for system in DESIGN_SYSTEMS:
        lines += [
            f"/// The {system} components.",
            f"pub mod {system} {{",
        ]
        for component in components:
            kit = kits[system][component]
            lines.append(
                f"    pub use floom_{system}::widgets::{kit['feat']}::"
                f"{kit['type']} as {alias_name(component)};"
            )
        names = ", ".join(f'"{alias_name(c)}"' for c in components)
        keys = ", ".join(f'"{c}"' for c in components)
        lines += [
            "",
            "    /// Every component this design system provides.",
            f"    pub const COMPONENTS: &[&str] = &[{names}];",
            "",
            "    /// The same components, by the key the satellite names them",
            "    /// after -- `text-field`, `datatable` -- which is what a page",
            "    /// module looks a component up by.",
            f"    pub const COMPONENT_KEYS: &[&str] = &[{keys}];",
            "}",
            "",
        ]
    path = os.path.join(GALLERY, "ds.rs")
    write(path, "\n".join(lines))
    format_rust(path)


def emit_props_sources(components: list, props_modules: list) -> None:
    lines = [
        "//! The props sources of the `floom-core-theme` crate.",
        "//!",
        "//! Generated by examples/floom-showcase/tools/gen.py -- do not edit by hand.",
        "//!",
        "//! The gallery's props tables are parsed out of these at run time, so a",
        "//! table cannot drift from the struct it describes.",
        "",
        "/// Each component with the props module that describes it.",
        "pub const COMPONENT_PROPS: &[(&str, &str)] = &[",
    ]
    for component, module in zip(components, props_modules):
        if module is None:
            continue
        lines.append(f'    ("{component}", "{module}"),')
    lines += ["];", ""]
    for module in props_modules:
        if module is None:
            continue
        lines += [
            f"/// The source of the `{module}` props module.",
            "pub const "
            f"{module.upper()}_PROPS: &str = include_str!(",
            '    "../../../../crates/ecosystem/floom-ui/crates/floom-core-theme/src/props/'
            f'{module}.rs"',
            ");",
            "",
        ]
    lines += [
        "/// The source of the props module named `module`, if there is one.",
        "///",
        "/// The name is matched after normalising the satellite's own directory",
        "/// names: the satellite spells some of them with a hyphen and some with",
        "/// an underscore, and both spell the same module.",
        "pub fn source_for(module: &str) -> Option<&'static str> {",
        "    let module = module.replace('-', \"_\");",
        "    Some(match module.as_str() {",
    ]
    for module in props_modules:
        if module is None:
            continue
        lines.append(f'        "{module}" => {module.upper()}_PROPS,')
    lines += [
        "        _ => return None,",
        "    })",
        "}",
        "",
    ]
    path = os.path.join(GALLERY, "props_sources.rs")
    write(path, "\n".join(lines))
    format_rust(path)


def main() -> None:
    kits = scan_kits()
    component_sets = [set(kits[system]) for system in DESIGN_SYSTEMS]
    shared = set.intersection(*component_sets)
    components = sorted(shared)

    for system in DESIGN_SYSTEMS:
        only_here = sorted(set(kits[system]) - shared)
        if only_here:
            print(
                f"gen.py: note: {system} has {len(only_here)} crate(s) with no "
                f"counterpart in every design system, skipped: {only_here}"
            )

    for system in DESIGN_SYSTEMS:
        for component in components:
            kit = kits[system][component]
            mod = os.path.join(kit["dir"], "src", "widgets", kit["feat"] + ".rs")
            kit["type"] = main_type(mod)

    props_modules = []
    for component in components:
        module = component.replace("-", "_")
        if not os.path.isfile(os.path.join(PROPS_DIR, f"{module}.rs")):
            module = None
        props_modules.append(module)

    deps = []
    for system in DESIGN_SYSTEMS:
        kit_dir = os.path.join(SATELLITE, "floom-" + system)
        relative = os.path.relpath(kit_dir, SHOWCASE)
        deps.append(("floom-" + system, relative.replace(os.sep, "/")))

    check_manifest(deps)
    emit_ds_rs(kits, components)
    emit_props_sources(components, props_modules)

    print(
        f"{len(components)} components, {len(deps)} kit deps, "
        f"{sum(1 for m in props_modules if m)} props modules"
    )


if __name__ == "__main__":
    main()
