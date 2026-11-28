//! The settings a check is made under (docs/spec.md, "The settings").

/// Whether a link's text must name an item on its first line.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum NameRule {
    /// The text is one code span, and the first line holds its name.
    #[default]
    FirstLine,
    /// The text is not looked at.
    Off,
}

/// Whether a link must have a record.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Records {
    /// A link with no record is a problem.
    #[default]
    Required,
    /// A link with no record is checked without one.
    Optional,
}

/// The settings of a check.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Options {
    /// The name rule.
    pub name: NameRule,
    /// Whether records are required.
    pub records: Records,
}
