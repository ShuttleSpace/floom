#[derive(Debug, Clone, PartialEq)]
pub struct TimelineItem {
    /// Heading shown next to the timeline dot.
    pub title: String,
    /// Supporting text shown under the title.
    pub description: String,
}

#[derive(Debug, Clone, Default)]
pub struct TimelineProps {
    /// Ordered list of events, top to bottom.
    pub items: Vec<TimelineItem>,
}
