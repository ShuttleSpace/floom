// SPDX-License-Identifier: MIT
//! Named stories over the catalog's fixtures.
//!
//! A story is metadata: which catalog component it shows and which goldens
//! hold it. Its scene is the catalog entry's own [`ComponentDescriptor::build`],
//! so the gallery, a headless test, and a snapshot test cannot drift apart by
//! describing the same widget twice.

use std::sync::OnceLock;

use floom_core::WidgetAny;
use floom_snapshot::Tolerance;

use crate::catalog::{ComponentDescriptor, DesignSystemChoice, PreviewValues, catalog};
use crate::{GalleryError, PreviewEnvironment, PreviewFrame, PreviewHost};

/// Which goldens a story is checked by, and how closely its pixels must match.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StorySnapshot {
    pub scene: bool,
    pub semantics: bool,
    pub pixels: bool,
    pub tolerance: Tolerance,
}

/// One story. `component` names the catalog entry that owns the scene.
#[derive(Debug, Clone)]
pub struct Story {
    pub id: &'static str,
    pub title: &'static str,
    pub description: &'static str,
    pub component: &'static str,
    pub snapshot: StorySnapshot,
}

impl Story {
    /// The catalog entry this story renders.
    pub fn entry(&self) -> &'static ComponentDescriptor {
        PreviewHost::component(self.component).expect("a story names a catalog entry")
    }

    /// Build the story's scene through that entry.
    pub fn build(
        &self,
        values: &PreviewValues,
        design_system: DesignSystemChoice,
    ) -> Box<dyn WidgetAny> {
        self.entry().build(values, design_system)
    }

    /// Render the story with its catalog entry's default properties.
    pub fn render(&self, environment: PreviewEnvironment) -> Result<PreviewFrame, GalleryError> {
        PreviewHost::render_with(self.component, environment, &PreviewValues::new())
    }

    /// Golden basename for this story.
    pub fn snapshot_name(&self) -> String {
        format!("gallery-{}", self.id)
    }
}

/// Every story, derived from [`catalog`] so the two id lists stay one list.
pub fn stories() -> &'static [Story] {
    static STORIES: OnceLock<Vec<Story>> = OnceLock::new();
    STORIES.get_or_init(|| {
        catalog()
            .iter()
            .map(|entry| Story {
                id: entry.id,
                title: entry.name,
                description: entry.description,
                component: entry.id,
                snapshot: StorySnapshot {
                    scene: true,
                    semantics: true,
                    pixels: true,
                    tolerance: Tolerance::EXACT,
                },
            })
            .collect()
    })
}

/// Look up a story by its stable id.
pub fn story(id: &str) -> Option<&'static Story> {
    stories().iter().find(|story| story.id == id)
}
