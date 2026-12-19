#![cfg(feature = "progress_linear")]
//! Cupertino's linear progress adapter resolves its style and maps indeterminate mode.

use floom_core_theme::global_theme::DesignSystem;
use floom_core_theme::theme::MultiTheme;
use floom_cupertino::widgets::progress_linear::CupertinoProgressLinear;
use floom_widgets::{Indeterminate, PercentRounding};

#[test]
fn cupertino_adapter_maps_style_and_indeterminate_mode() {
    let progress = CupertinoProgressLinear::new()
        .with_theme(MultiTheme::new_for(DesignSystem::Cupertino))
        .value(40.0)
        .indeterminate(true);
    let style = progress.resolved_style();
    assert_eq!(style.design_system, "cupertino");
    assert!(style.track_height > 0.0);
    assert_eq!(progress.indeterminate_mode(), Indeterminate::StaticSegment);
    let engine = progress.linear_progress_style();
    assert_eq!(engine.fill_radius, Some(style.fill_radius));
    assert_eq!(engine.percent_rounding, PercentRounding::Truncate);
}
