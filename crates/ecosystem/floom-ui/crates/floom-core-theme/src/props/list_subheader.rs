#[derive(Debug, Clone, PartialEq, Default)]
pub struct ListSubheaderProps {
    /// Subheader text.
    pub text: String,
    /// Whether the subheader is inset (greater left padding for nested lists).
    pub inset: bool,
}
