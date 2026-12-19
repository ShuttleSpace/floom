// SPDX-License-Identifier: MIT
//! The component registry: entry metadata, controls, and fixture factories.

use std::collections::BTreeMap;

use floom_core::WidgetAny;
use floom_core_theme::global_theme::DesignSystem;
use floom_core_theme::theme::{MultiTheme, Theme};
use serde::Serialize;

use crate::fixtures;

/// A fixture builder: real Floom widgets for one entry under a pinned kit.
pub(crate) type FixtureFactory =
    fn(&PreviewValues, DesignSystemChoice, &MultiTheme) -> Box<dyn WidgetAny>;

/// The design systems a preview can pin.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum DesignSystemChoice {
    Material,
    Cupertino,
    Fluent,
}

impl DesignSystemChoice {
    pub const ALL: [Self; 3] = [Self::Material, Self::Cupertino, Self::Fluent];

    pub fn id(self) -> &'static str {
        match self {
            Self::Material => "material",
            Self::Cupertino => "cupertino",
            Self::Fluent => "fluent",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Material => "Material",
            Self::Cupertino => "Cupertino",
            Self::Fluent => "Fluent",
        }
    }

    pub fn raw(self) -> DesignSystem {
        match self {
            Self::Material => DesignSystem::Material,
            Self::Cupertino => DesignSystem::Cupertino,
            Self::Fluent => DesignSystem::Fluent,
        }
    }

    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|choice| choice.id() == id)
    }
}

/// Light or dark palette for the preview.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum ThemeMode {
    Light,
    Dark,
}

impl ThemeMode {
    pub const ALL: [Self; 2] = [Self::Light, Self::Dark];

    pub fn id(self) -> &'static str {
        match self {
            Self::Light => "light",
            Self::Dark => "dark",
        }
    }

    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|mode| mode.id() == id)
    }
}

/// Which presenter renders the preview.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum PreviewRenderer {
    Software,
    Web,
}

impl PreviewRenderer {
    pub const ALL: [Self; 2] = [Self::Software, Self::Web];

    pub fn id(self) -> &'static str {
        match self {
            Self::Software => "software",
            Self::Web => "web",
        }
    }

    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|renderer| renderer.id() == id)
    }
}

/// An editable preview property.
#[derive(Debug, Clone, PartialEq)]
pub enum ControlKind {
    Text {
        default: String,
    },
    Toggle {
        default: bool,
    },
    Choice {
        options: Vec<ControlOption>,
        default: usize,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ControlOption {
    pub value: String,
    pub label: String,
}

impl ControlOption {
    fn new(value: &str, label: &str) -> Self {
        Self {
            value: value.to_string(),
            label: label.to_string(),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ControlSpec {
    pub key: &'static str,
    pub label: &'static str,
    pub kind: ControlKind,
}

impl ControlSpec {
    fn text(key: &'static str, label: &'static str, default: &str) -> Self {
        Self {
            key,
            label,
            kind: ControlKind::Text {
                default: default.to_string(),
            },
        }
    }

    fn toggle(key: &'static str, label: &'static str, default: bool) -> Self {
        Self {
            key,
            label,
            kind: ControlKind::Toggle { default },
        }
    }

    fn default_value(&self) -> String {
        match &self.kind {
            ControlKind::Text { default } => default.clone(),
            ControlKind::Toggle { default } => default.to_string(),
            ControlKind::Choice { options, default } => options
                .get(*default)
                .map(|option| option.value.clone())
                .unwrap_or_default(),
        }
    }
}

/// Logical viewport of one fixture.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PreviewViewport {
    pub width: u32,
    pub height: u32,
}

/// One gallery entry. Public metadata is read through fields and methods; the
/// fixture stays private so callers go through the real preview host.
#[derive(Debug, Clone)]
pub struct ComponentDescriptor {
    pub id: &'static str,
    pub name: &'static str,
    pub category: &'static str,
    pub description: &'static str,
    pub viewport: PreviewViewport,
    pub controls: Vec<ControlSpec>,
    pub source: &'static str,
    pub api_docs: &'static str,
    fixture: FixtureFactory,
}

impl ComponentDescriptor {
    /// Default values for every declared control.
    pub fn default_values(&self) -> PreviewValues {
        let mut values = PreviewValues::default();
        for control in &self.controls {
            values.set(control.key, control.default_value());
        }
        values
    }

    /// Build the real component tree for these values, wrapped on the themed
    /// fixture surface. Used by [`crate::PreviewHost`] and the golden tests.
    pub fn build(
        &self,
        values: &PreviewValues,
        design_system: DesignSystemChoice,
    ) -> Box<dyn WidgetAny> {
        let fixture = self.fixture;
        let owned = values.clone();
        let theme = MultiTheme::pinned(design_system.raw());
        let surface = theme.colors().surface;
        let background = floom_core::Color::rgba(surface.r, surface.g, surface.b, surface.a);
        Box::new(
            floom_widgets::Surface::new()
                .background(background)
                .padding(floom_core::Insets::uniform(16.0))
                .push(move || {
                    let theme = MultiTheme::pinned(design_system.raw());
                    fixture(&owned, design_system, &theme)
                }),
        )
    }
}

/// A validated set of property values for one preview.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PreviewValues {
    values: BTreeMap<String, String>,
}

impl PreviewValues {
    pub fn new() -> Self {
        Self::default()
    }

    /// Insert a raw value. Validation happens when the preview is rendered.
    pub fn set(&mut self, key: impl Into<String>, value: impl Into<String>) {
        self.values.insert(key.into(), value.into());
    }

    pub fn get(&self, key: &str) -> Option<&str> {
        self.values.get(key).map(String::as_str)
    }

    pub fn iter(&self) -> impl Iterator<Item = (&str, &str)> {
        self.values
            .iter()
            .map(|(key, value)| (key.as_str(), value.as_str()))
    }

    /// Text value, falling back when the control is absent.
    pub fn text(&self, key: &str, fallback: &str) -> String {
        self.get(key).unwrap_or(fallback).to_string()
    }

    /// Boolean value, falling back when the control is absent.
    pub fn flag(&self, key: &str, fallback: bool) -> bool {
        match self.get(key) {
            Some(value) => value == "true",
            None => fallback,
        }
    }
}

/// What the preview host should render.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PreviewEnvironment {
    pub theme: ThemeMode,
    pub design_system: DesignSystemChoice,
    pub renderer: PreviewRenderer,
    pub scale: f64,
    /// Register the bundled public-domain Ahem face as the sans-serif default,
    /// giving reusable text metrics and stable glyph blocks for goldens. Turn
    /// off to inspect the systems' normal fonts in a live preview.
    pub deterministic_fonts: bool,
}

impl Default for PreviewEnvironment {
    fn default() -> Self {
        Self {
            theme: ThemeMode::Light,
            design_system: DesignSystemChoice::Material,
            renderer: PreviewRenderer::Software,
            scale: 1.0,
            deterministic_fonts: true,
        }
    }
}

/// The built-in gallery entries. Six representative components over the real
/// Material, Cupertino, and Fluent widget factories.
pub fn catalog() -> &'static [ComponentDescriptor] {
    static CATALOG: std::sync::OnceLock<Vec<ComponentDescriptor>> = std::sync::OnceLock::new();
    CATALOG.get_or_init(|| {
        vec![
            ComponentDescriptor {
                id: "button",
                name: "Button",
                category: "Actions",
                description: "Primary action with a label and enabled state.",
                viewport: PreviewViewport { width: 360, height: 180 },
                controls: vec![
                    ControlSpec::text("label", "Label", "Save document"),
                    ControlSpec::toggle("disabled", "Disabled", false),
                ],
                source: "Button::new()\n    .label(\"Save document\")\n    .with_theme(theme)\n    .view()",
                api_docs: "docs/api/component-gallery.md#button",
                fixture: fixtures::button,
            },
            ComponentDescriptor {
                id: "text",
                name: "Text",
                category: "Content",
                description: "Themed text run with automatic wrapping.",
                viewport: PreviewViewport { width: 400, height: 180 },
                controls: vec![ControlSpec::text(
                    "content",
                    "Content",
                    "A themed paragraph that updates as you type.",
                )],
                source: "Text::new(\"A themed paragraph…\")\n    .with_theme(theme)\n    .view()",
                api_docs: "docs/api/component-gallery.md#text",
                fixture: fixtures::text,
            },
            ComponentDescriptor {
                id: "text-input",
                name: "TextInput",
                category: "Forms",
                description: "Single-line field with placeholder and value.",
                viewport: PreviewViewport { width: 360, height: 180 },
                controls: vec![
                    ControlSpec::text("placeholder", "Placeholder", "Email address"),
                    ControlSpec::text("value", "Value", "ada@example.com"),
                    ControlSpec::toggle("disabled", "Disabled", false),
                ],
                source: "TextField::new()\n    .placeholder(\"Email address\")\n    .value(\"ada@example.com\")\n    .with_theme(theme)\n    .view()",
                api_docs: "docs/api/component-gallery.md#textinput",
                fixture: fixtures::text_input,
            },
            ComponentDescriptor {
                id: "checkbox",
                name: "Checkbox",
                category: "Forms",
                description: "Boolean option with a label, checked state, and enabled state.",
                viewport: PreviewViewport { width: 360, height: 180 },
                controls: vec![
                    ControlSpec::text("label", "Label", "Enable notifications"),
                    ControlSpec::toggle("checked", "Checked", true),
                    ControlSpec::toggle("disabled", "Disabled", false),
                ],
                source: "Checkbox::new(\"Enable notifications\")\n    .checked(true)\n    .with_theme(theme)\n    .view()",
                api_docs: "docs/api/component-gallery.md#checkbox",
                fixture: fixtures::checkbox,
            },
            ComponentDescriptor {
                id: "card",
                name: "Card",
                category: "Surfaces",
                description: "Elevated surface holding a title and body.",
                viewport: PreviewViewport { width: 420, height: 280 },
                controls: vec![
                    ControlSpec::text("title", "Title", "Release ready"),
                    ControlSpec::text("body", "Body", "All checks passed on the reference renderer."),
                    ControlSpec {
                        key: "elevation",
                        label: "Elevation",
                        kind: ControlKind::Choice {
                        options: vec![
                            ControlOption::new("0", "Elevation 0"),
                            ControlOption::new("1", "Elevation 1"),
                            ControlOption::new("2", "Elevation 2"),
                            ControlOption::new("3", "Elevation 3"),
                            ControlOption::new("4", "Elevation 4"),
                            ControlOption::new("5", "Elevation 5"),
                        ],
                        default: 2,
                        },
                    },
                ],
                source: "Card::new()\n    .elevation(2)\n    .surface()\n    // title and body children",
                api_docs: "docs/api/component-gallery.md#card",
                fixture: fixtures::card,
            },
            ComponentDescriptor {
                id: "list",
                name: "List",
                category: "Collections",
                description: "Comma-separated items shown as a real themed list.",
                viewport: PreviewViewport { width: 360, height: 260 },
                controls: vec![ControlSpec::text("items", "Items (comma-separated)", "Inbox, Drafts, Sent")],
                source: "List::new()\n    .item(\"Inbox\", || {})\n    .with_theme(theme)\n    .view()",
                api_docs: "docs/api/component-gallery.md#list",
                fixture: fixtures::list,
            },
        ]
    })
}

/// Six representative components satisfy the gallery acceptance fixture set.
pub fn catalog_ids() -> Vec<&'static str> {
    catalog().iter().map(|entry| entry.id).collect()
}
