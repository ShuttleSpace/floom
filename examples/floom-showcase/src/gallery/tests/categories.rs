//! The category tests hold each category to its contract: every component in
//! it has real samples, those samples actually render, and each component
//! states what it does.
//!
//! A page with no samples is a page that shows a name and nothing else, which
//! is not a gallery. Every component therefore needs at least two samples --
//! one showing its common configuration and one showing a variation -- and
//! each of them has to mount and paint.

use floom::floom_types::Size;
use floom_testkit::TestApp;

use crate::gallery::registry;

const WINDOW: Size = Size::new(1280.0, 860.0);

/// The components of the Actions category, by the name a reader sees.
const ACTIONS: &[&str] = &[
    "Button",
    "ButtonGroup",
    "CheckboxBtn",
    "ChipGroup",
    "ConfirmEdit",
    "Counter",
    "ExpansionPanels",
    "FloatingActionButton",
    "IconButton",
    "ItemGroup",
    "ListGroup",
    "ListSubheader",
    "Radio",
    "RadioGroup",
    "Rating",
    "SpeedDial",
    "Stepper",
    "Switch",
];

/// The components of the Forms category, by the name a reader sees.
const FORMS: &[&str] = &[
    "Autocomplete",
    "Checkbox",
    "ColorPicker",
    "Combobox",
    "DatePicker",
    "FileInput",
    "Form",
    "NumberInput",
    "OTPInput",
    "RangeSlider",
    "Select",
    "Slider",
    "TextField",
    "Textarea",
    "TimePicker",
    "ValidationMessages",
];

/// The components of the Data display category, by the name a reader sees.
const DATA: &[&str] = &[
    "Avatar",
    "Badge",
    "Calendar",
    "Card",
    "Carousel",
    "Chip",
    "Code",
    "DataIterator",
    "DataTable",
    "Icon",
    "Image",
    "Kbd",
    "List",
    "ListItem",
    "Pagination",
    "Sparkline",
    "Table",
    "Text",
    "Timeline",
    "Treeview",
    "VirtualScroller",
];

/// The components of the Feedback category, by the name a reader sees.
const FEEDBACK: &[&str] = &[
    "Alert",
    "Banner",
    "Dialog",
    "EmptyState",
    "Menu",
    "Overlay",
    "Sheet",
    "Snackbar",
    "Tooltip",
];

/// The components of the Navigation & layout category, by the name a reader
/// sees.
const LAYOUT: &[&str] = &[
    "App",
    "AppBar",
    "BottomNavigation",
    "Breadcrumbs",
    "Container",
    "Divider",
    "Footer",
    "Grid",
    "Hover",
    "Main",
    "NavigationDrawer",
    "Parallax",
    "Responsive",
    "SlideGroup",
    "Spacer",
    "SystemBar",
    "Tabs",
    "Toolbar",
    "Window",
];

/// The components of the Motion, progress & providers category, by the name a
/// reader sees.
const MOTION: &[&str] = &[
    "DateAdapterProvider",
    "DefaultsProvider",
    "DisplayProvider",
    "ExpandTransition",
    "FadeTransition",
    "IconsProvider",
    "InfiniteScroller",
    "LocaleProvider",
    "ProgressCircular",
    "ProgressLinear",
    "PullToRefresh",
    "ScaleTransition",
    "SkeletonLoader",
    "SlideTransition",
    "ThemeProvider",
];

/// The provider components: pure service layers with no visual output of their
/// own, whose samples must say so in a note.
const MOTION_PROVIDERS: &[&str] = &[
    "DateAdapterProvider",
    "DefaultsProvider",
    "DisplayProvider",
    "IconsProvider",
    "LocaleProvider",
    "ThemeProvider",
];

/// The components a sample may show nothing of.
///
/// A spacer is empty space; a transition with its flag down has no child to
/// show; a provider is a service layer with no visual of its own. A reader
/// looking at such a sample needs to be told what they are looking at, so
/// every one of these samples carries a note. Without one, the sample is an
/// empty column with no explanation.
const MAY_SHOW_NOTHING: &[&str] = &[
    // Navigation & layout
    "Spacer",
    // Motion, progress & providers
    "DateAdapterProvider",
    "DefaultsProvider",
    "DisplayProvider",
    "ExpandTransition",
    "FadeTransition",
    "IconsProvider",
    "LocaleProvider",
    "ScaleTransition",
    "SlideTransition",
    "ThemeProvider",
];

/// The components that fire no event at all.
///
/// A button group arranges other buttons; a list subheader is a heading; a
/// validation-message list is told what to show rather than reporting that
/// something went wrong. None of them has anything to report, so their pages
/// say so by listing no events rather than by inventing one.
const SILENT: &[&str] = &[
    // Actions
    "ButtonGroup",
    "ListSubheader",
    // Forms
    "ValidationMessages",
    // Data display
    "Avatar",
    "Badge",
    "Card",
    "Code",
    "DataIterator",
    "Icon",
    "Image",
    "Kbd",
    "Sparkline",
    "Table",
    "Text",
    "Timeline",
    // Feedback
    "EmptyState",
    "Sheet",
    "Tooltip",
    // Navigation & layout
    "App",
    "AppBar",
    "Container",
    "Divider",
    "Footer",
    "Grid",
    "Main",
    "NavigationDrawer",
    "Parallax",
    "Responsive",
    "Spacer",
    "SystemBar",
    "Toolbar",
    // Motion, progress & providers
    "DateAdapterProvider",
    "DefaultsProvider",
    "DisplayProvider",
    "ExpandTransition",
    "FadeTransition",
    "IconsProvider",
    "LocaleProvider",
    "ProgressCircular",
    "ProgressLinear",
    "ScaleTransition",
    "SkeletonLoader",
    "SlideTransition",
    "ThemeProvider",
];

/// The components that are overlays.
///
/// An overlay that is not revealed paints nothing, which would make a
/// headless "it painted" assertion vacuous. So each of these pages has to
/// say how it is revealed.
const OVERLAYS: &[&str] = &["Dialog", "Menu", "Overlay", "Sheet", "Snackbar", "Tooltip"];

/// Every component in a category shows at least two samples.
fn assert_two_samples_each(names: &[&str]) {
    for name in names {
        let page = registry::page_named(name).expect("page exists");
        assert!(
            page.samples.len() >= 2,
            "{name} has {} samples",
            page.samples.len()
        );
    }
}

/// Every component in a category says how to build it, and what it fires.
fn assert_states_what_it_does(names: &[&str]) {
    for name in names {
        let page = registry::page_named(name).expect("page exists");
        assert!(
            !page.api.methods.is_empty(),
            "{name} lists no methods; a reader cannot tell how to build it"
        );
        if SILENT.contains(name) {
            assert!(
                page.api.events.is_empty(),
                "{name} fires no event, so it should list none"
            );
        } else {
            assert!(
                !page.api.events.is_empty(),
                "{name} lists no events; a reader cannot tell what it fires"
            );
        }
    }
}

/// Every page in a category mounts and paints.
/// Every name in a category has a page in the registry.
///
/// Mounting is `pages.rs`'s job — it mounts every page once, and mounting the
/// same 98 pages a second time by category was 20 of this file's 25 seconds.
/// What only this list can catch is a name the category knows and the registry
/// does not.
fn assert_has_a_page(names: &[&str]) {
    for name in names {
        registry::page_named(name).unwrap_or_else(|| panic!("{name} has no page"));
    }
}

#[test]
fn every_actions_component_has_at_least_two_samples() {
    assert_two_samples_each(ACTIONS);
}

#[test]
fn every_actions_component_states_what_it_does() {
    assert_states_what_it_does(ACTIONS);
}

#[test]
fn every_actions_component_has_a_page() {
    assert_has_a_page(ACTIONS);
}

#[test]
fn every_forms_component_has_at_least_two_samples() {
    assert_two_samples_each(FORMS);
}

#[test]
fn every_forms_component_states_what_it_does() {
    assert_states_what_it_does(FORMS);
}

#[test]
fn every_forms_component_has_a_page() {
    assert_has_a_page(FORMS);
}

#[test]
fn every_data_display_component_has_at_least_two_samples() {
    assert_two_samples_each(DATA);
}

#[test]
fn every_data_display_component_states_what_it_does() {
    assert_states_what_it_does(DATA);
}

#[test]
fn every_data_display_component_has_a_page() {
    assert_has_a_page(DATA);
}

#[test]
fn every_feedback_component_has_at_least_two_samples() {
    assert_two_samples_each(FEEDBACK);
}

#[test]
fn every_feedback_component_states_what_it_does() {
    assert_states_what_it_does(FEEDBACK);
}

#[test]
fn every_feedback_component_has_a_page() {
    assert_has_a_page(FEEDBACK);
}

#[test]
fn every_layout_component_has_at_least_two_samples() {
    assert_two_samples_each(LAYOUT);
}

#[test]
fn every_layout_component_states_what_it_does() {
    assert_states_what_it_does(LAYOUT);
}

#[test]
fn every_layout_component_has_a_page() {
    assert_has_a_page(LAYOUT);
}

#[test]
fn every_motion_component_has_at_least_two_samples() {
    assert_two_samples_each(MOTION);
}

#[test]
fn every_motion_component_states_what_it_does() {
    assert_states_what_it_does(MOTION);
}

#[test]
fn every_motion_component_has_a_page() {
    assert_has_a_page(MOTION);
}

#[test]
fn every_provider_page_says_it_has_no_visual_of_its_own() {
    for name in MOTION_PROVIDERS {
        let page = registry::page_named(name).expect("page exists");
        assert!(
            page.samples.iter().all(|sample| sample.note.is_some()),
            "{name} is a provider and says nothing about having no visual of its own"
        );
    }
}

#[test]
fn every_sample_that_may_show_nothing_says_so() {
    for name in MAY_SHOW_NOTHING {
        let page = registry::page_named(name).expect("page exists");
        for sample in &page.samples {
            assert!(
                sample.note.is_some(),
                "{name}'s {} sample may show nothing and says nothing about it",
                sample.title
            );
        }
    }
}

#[test]
fn every_overlay_page_says_how_it_is_revealed() {
    for name in OVERLAYS {
        let page = registry::page_named(name).expect("page exists");
        assert!(
            page.samples.iter().any(|sample| sample.note.is_some()),
            "{name} is an overlay, and says nothing about how it is revealed"
        );
    }
}
