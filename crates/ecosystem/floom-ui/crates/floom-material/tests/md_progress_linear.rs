#![cfg(feature = "progress_linear")]
//! Material's linear progress adapter resolves its style and maps indeterminate mode.

use floom_core_theme::global_theme::DesignSystem;
use floom_core_theme::theme::MultiTheme;
use floom_material::widgets::progress_linear::MdProgressLinear;
use floom_widgets::{Indeterminate, PercentRounding};

#[test]
fn material_adapter_maps_style_and_indeterminate_mode() {
    let progress = MdProgressLinear::new()
        .with_theme(MultiTheme::new_for(DesignSystem::Material))
        .value(40.0)
        .indeterminate(true);
    let style = progress.resolved_style();
    assert_eq!(style.design_system, "material");
    assert!(style.height > 0.0);
    assert!(style.track_only_radius);
    assert_eq!(progress.indeterminate_mode(), Indeterminate::SlidingSegment);
    let engine = progress.linear_progress_style();
    assert_eq!(engine.fill_radius, None);
    assert_eq!(engine.percent_rounding, PercentRounding::Exact);
}
