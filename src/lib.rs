//! Checks that links from Markdown pages to lines of code still point at the items they name.
//!
//! A code link is written ``[`waits`](../src/table.rs#L42)``: its text is one code span that
//! names an item, and its fragment the lines it points to. The check reads each such link, and
//! reports it when the first line it points to no longer holds the name, or the link is malformed
//! (docs/spec.md, "The form" and "What is checked").
//!
//! [`check_tree`] checks every Markdown file under a directory, [`markdown_files`] lists them, and
//! [`check_files`] checks the files given.

use std::fmt;
use std::path::PathBuf;

mod check;
mod link;
mod walk;

pub use check::{check_files, check_tree};
pub use walk::markdown_files;

/// One code link that is wrong.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Problem {
    /// The Markdown file as text, with `/` between its parts: the path's `to_string_lossy`, with
    /// each `\` written as `/` only where `\` is the platform's separator, so a file given as
    /// `./a` or as an absolute path is written as it was given.
    pub file: String,
    /// The link's line in that file, from 1.
    pub line: usize,
    /// The link's column in that line, in `char`s, from 1.
    pub column: usize,
    /// The link's destination, as the Markdown parser gives it.
    pub destination: String,
    /// What is wrong.
    pub kind: ProblemKind,
}

/// What is wrong with a code link, in the order the checks are made: a link gets only the first
/// that applies (docs/spec.md, "What is checked").
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProblemKind {
    /// The fragment is not `L<n>` or `L<n>-L<n>`, with `<n>` one to nine digits, the first not `0`.
    BadFragment,
    /// The fragment is a range whose last line is before its first.
    ReversedRange,
    /// The link's text is not exactly one code span.
    TextNotCode,
    /// The name taken from the code span is empty, as for `Table::` or `()`.
    EmptyName,
    /// The target is not a regular file.
    MissingFile,
    /// The target's bytes are not UTF-8.
    NotText,
    /// A line the fragment names is past the target's last line.
    PastEnd {
        /// The first line named that is past the end: the first, if it is, else the last.
        line: usize,
        /// The target's number of lines.
        count: usize,
    },
    /// The first line the fragment names does not contain the name as a whole word.
    NameNotOnLine {
        /// The first line the fragment names.
        line: usize,
        /// The name sought.
        name: String,
        /// Every line of the target that does contain the name, in rising order.
        found: Vec<usize>,
    },
}

/// What a check found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Report {
    /// The number of Markdown files read, a file given twice counted twice.
    pub files: usize,
    /// The number of code links in them, those with a problem included.
    pub links: usize,
    /// The problems, in the files' order and then the links'.
    pub problems: Vec<Problem>,
}

/// Why a check could not be made.
#[derive(Debug)]
pub enum Error {
    /// The root is not a directory: it does not exist, or is something else.
    NotADirectory {
        /// The root, as given.
        path: PathBuf,
    },
    /// The walk of the root failed.
    Walk(ignore::Error),
    /// The root holds no Markdown file that the walk keeps.
    NoMarkdown {
        /// The root, as given.
        path: PathBuf,
    },
    /// A Markdown file, or a target that is a regular file, could not be read.
    Read {
        /// The Markdown file as given, or the target's path joined to the root.
        path: PathBuf,
        /// Why it could not be read.
        source: std::io::Error,
    },
    /// A Markdown file is not UTF-8.
    NotUtf8 {
        /// The Markdown file, as given.
        path: PathBuf,
    },
}

/// The reason text, as in `line 8 does not contain "waits"; it is on line 9`.
impl fmt::Display for ProblemKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            // `r##"…"##` is a raw string: no escapes, and it ends only at `"##`, so the text may
            // hold `"#`.
            Self::BadFragment => {
                f.write_str(r##"the fragment is not "#L<line>" or "#L<first>-L<last>""##)
            }
            Self::ReversedRange => f.write_str("the range ends before it starts"),
            Self::TextNotCode => f.write_str("the link's text is not one code span"),
            Self::EmptyName => f.write_str("the link's text names no item"),
            Self::MissingFile => f.write_str("no such file"),
            Self::NotText => f.write_str("the file is not UTF-8 text"),
            Self::PastEnd { line, count } => {
                write!(f, "line {line} is past the last line ({count})")
            }
            Self::NameNotOnLine { line, name, found } => {
                let hint = link::hint(*line, found);
                write!(f, r#"line {line} does not contain "{name}"{hint}"#)
            }
        }
    }
}

/// The problem's line without its `\n`: `{file}:{line}:{column}: link to {destination}: {reason}`.
impl fmt::Display for Problem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self {
            file,
            line,
            column,
            destination,
            kind,
        } = self;
        write!(f, "{file}:{line}:{column}: link to {destination}: {kind}")
    }
}

/// Each problem's line and `\n`, then `files: {files}, code links: {links}, problems: {problems}`
/// and `\n`.
impl fmt::Display for Report {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for problem in &self.problems {
            writeln!(f, "{problem}")?;
        }
        writeln!(
            f,
            "files: {}, code links: {}, problems: {}",
            self.files,
            self.links,
            self.problems.len()
        )
    }
}

/// One line with no `\n`, each path written with `display()`.
impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotADirectory { path } => write!(f, "{} is not a directory", path.display()),
            Self::Walk(source) => write!(f, "can't list the Markdown files: {source}"),
            Self::NoMarkdown { path } => write!(f, "no Markdown files under {}", path.display()),
            Self::Read { path, source } => write!(f, "can't read {}: {source}", path.display()),
            Self::NotUtf8 { path } => write!(f, "{} is not UTF-8 text", path.display()),
        }
    }
}

/// The source is always `None`: the text of [`Error::Walk`] and [`Error::Read`] already ends with
/// the wrapped error's, which a reporter that walks the sources would print again. The wrapped
/// error is still in the variant's field.
impl std::error::Error for Error {}
