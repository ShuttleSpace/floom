#[derive(Debug, Clone, Default)]
pub struct TextProps {
    pub content: String,
    pub max_lines: Option<usize>,
    pub is_selectable: bool,
}
