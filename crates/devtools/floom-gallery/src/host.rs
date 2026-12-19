// SPDX-License-Identifier: MIT
//! Selection and property controls over the static component catalog.

use crate::catalog::{
    ControlKind, DesignSystemChoice, PreviewEnvironment, PreviewRenderer, PreviewValues, ThemeMode,
    catalog,
};
use crate::{GalleryError, PreviewFrame, render};

/// A stateful preview session: which entry is selected, its controls, and the
/// environment it renders in.
#[derive(Debug, Clone)]
pub struct PreviewHost {
    selected: usize,
    environment: PreviewEnvironment,
    properties: PreviewValues,
}

impl Default for PreviewHost {
    fn default() -> Self {
        Self::new()
    }
}

impl PreviewHost {
    /// Select the first entry with its defaults and default environment.
    pub fn new() -> Self {
        let entries = catalog();
        let properties = entries
            .first()
            .map(|entry| entry.default_values())
            .unwrap_or_default();
        Self {
            selected: 0,
            environment: PreviewEnvironment::default(),
            properties,
        }
    }

    pub fn entries(&self) -> &'static [crate::ComponentDescriptor] {
        catalog()
    }

    pub fn selected_index(&self) -> usize {
        self.selected
    }

    pub fn selected(&self) -> &'static crate::ComponentDescriptor {
        &catalog()[self.selected]
    }

    pub fn environment(&self) -> &PreviewEnvironment {
        &self.environment
    }

    pub fn properties(&self) -> &PreviewValues {
        &self.properties
    }

    /// Select by id and reset controls to the entry's defaults.
    pub fn select(&mut self, id: &str) -> Result<(), GalleryError> {
        let index = catalog()
            .iter()
            .position(|entry| entry.id == id)
            .ok_or_else(|| GalleryError::UnknownComponent(id.to_string()))?;
        self.select_index(index)
    }

    /// Select by catalog index and reset controls to the entry's defaults.
    pub fn select_index(&mut self, index: usize) -> Result<(), GalleryError> {
        let entry = catalog()
            .get(index)
            .ok_or_else(|| GalleryError::UnknownComponent(index.to_string()))?;
        self.selected = index;
        self.properties = entry.default_values();
        Ok(())
    }

    pub fn set_theme(&mut self, theme: ThemeMode) {
        self.environment.theme = theme;
    }

    pub fn set_design_system(&mut self, design_system: DesignSystemChoice) {
        self.environment.design_system = design_system;
    }

    pub fn set_renderer(&mut self, renderer: PreviewRenderer) {
        self.environment.renderer = renderer;
    }

    pub fn set_deterministic_fonts(&mut self, deterministic: bool) {
        self.environment.deterministic_fonts = deterministic;
    }

    pub fn set_scale(&mut self, scale: f64) -> Result<(), GalleryError> {
        render::validate_scale(scale)?;
        self.environment.scale = scale;
        Ok(())
    }

    /// Update one control after validating it against the entry's schema.
    pub fn set_property(&mut self, key: &str, value: &str) -> Result<(), GalleryError> {
        let entry = self.selected();
        validate_property(entry, key, value)?;
        self.properties.set(key, value);
        Ok(())
    }

    /// Restore every control of the selected entry to its default.
    pub fn reset_properties(&mut self) {
        self.properties = self.selected().default_values();
    }

    /// Render the selected entry with its current properties and environment.
    pub fn render(&self) -> Result<PreviewFrame, GalleryError> {
        let entry = self.selected();
        for (key, value) in self.properties.iter() {
            validate_property(entry, key, value)?;
        }
        render::render_entry(entry, &self.environment, &self.properties)
    }

    /// Render one entry with default properties and a given environment.
    pub fn render_id(
        id: &str,
        environment: PreviewEnvironment,
    ) -> Result<PreviewFrame, GalleryError> {
        Self::render_with(id, environment, &PreviewValues::new())
    }

    /// Render one entry with overrides applied over its declared defaults.
    pub fn render_with(
        id: &str,
        environment: PreviewEnvironment,
        overrides: &PreviewValues,
    ) -> Result<PreviewFrame, GalleryError> {
        let entry = catalog()
            .iter()
            .find(|entry| entry.id == id)
            .ok_or_else(|| GalleryError::UnknownComponent(id.to_string()))?;
        let mut values = entry.default_values();
        for (key, value) in overrides.iter() {
            validate_property(entry, key, value)?;
            values.set(key, value);
        }
        render::render_entry(entry, &environment, &values)
    }

    /// Look up a catalog entry by stable id.
    pub fn component(id: &str) -> Option<&'static crate::ComponentDescriptor> {
        catalog().iter().find(|entry| entry.id == id)
    }
}

fn validate_property(
    entry: &crate::ComponentDescriptor,
    key: &str,
    value: &str,
) -> Result<(), GalleryError> {
    let Some(control) = entry.controls.iter().find(|control| control.key == key) else {
        return Err(GalleryError::InvalidProperty {
            key: key.to_string(),
            reason: "not declared by this component".to_string(),
        });
    };
    match &control.kind {
        ControlKind::Text { .. } => Ok(()),
        ControlKind::Toggle { .. } => {
            if value == "true" || value == "false" {
                Ok(())
            } else {
                Err(GalleryError::InvalidProperty {
                    key: key.to_string(),
                    reason: "expected true or false".to_string(),
                })
            }
        }
        ControlKind::Choice { options, .. } => {
            if options.iter().any(|option| option.value == value) {
                Ok(())
            } else {
                Err(GalleryError::InvalidProperty {
                    key: key.to_string(),
                    reason: format!(
                        "expected one of: {}",
                        options
                            .iter()
                            .map(|option| option.value.as_str())
                            .collect::<Vec<_>>()
                            .join(", ")
                    ),
                })
            }
        }
    }
}
