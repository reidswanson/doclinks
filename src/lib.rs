//! Checks that links from Markdown pages to lines of code still point at the lines they were
//! written for.
//!
//! A code link is written ``[`waits`](../src/table.rs#L42 "335f556c")``: its text is one code
//! span that names an item, its fragment the lines it points to, and its title a record, the
//! hashes of the text those lines held when it was recorded. The check reads each such link and
//! reports it when it is malformed, when its file or its lines are not there, when its first line
//! no longer holds the recorded text, when that line no longer holds the name, when it has no
//! record and one is required, or when its lines have been edited and the recorded ones stand
//! whole at another place. Any other link whose first line is right and whose range has been
//! edited since it was recorded is changed: listed after the problems, and not one of them
//! (docs/spec.md, "The form", "The record" and "What is checked"). [`Options`] say whether the
//! name is looked for and whether a record is required (docs/spec.md, "The settings").
//!
//! [`check_tree`] checks every Markdown file under a directory, [`markdown_files`] lists them, and
//! [`check_files`] checks the files given.
//!
//! Three functions rewrite pages (docs/spec.md, "Fixing and recording"): [`fix_files`] and
//! [`fix_tree`] put a link whose lines moved back on them, and [`record_files`] gives a link its
//! record now. Each returns a [`Rewrite`] for every link it acted on.

use std::fmt;
use std::path::PathBuf;

mod check;
mod link;
mod record;
mod rewrite;
mod settings;
mod walk;

pub use check::{check_files, check_tree};
pub use rewrite::{Action, RecordTarget, Rewrite, Was, fix_files, fix_tree, record_files};
pub use settings::{NameRule, Options, Records};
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

/// One code link with no problem whose lines are not the ones recorded (docs/spec.md,
/// "Changed links").
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Changed {
    /// The Markdown file, as `Problem::file`.
    pub file: String,
    /// The link's line in that file, from 1.
    pub line: usize,
    /// The link's column in that line, in `char`s, from 1.
    pub column: usize,
    /// The link's destination, as the Markdown parser gives it.
    pub destination: String,
    /// The first line the fragment names.
    pub first: usize,
    /// The last line the fragment names.
    pub last: usize,
}

/// What is wrong with a code link, in the order the checks are made: a link gets only the first
/// that applies. Records are read after the link's text, and a drift is looked for before the name
/// (docs/spec.md, "The problems").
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
    /// The title is not empty and is not a record of the link's form.
    BadRecord,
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
        /// The link's candidates, in rising order, when it has a record and its first line is
        /// past the end or has not the recorded hash; empty otherwise.
        found: Vec<usize>,
    },
    /// The link has a record, and its first line's hash is not the record's first hash.
    Drifted {
        /// The first line the fragment names.
        line: usize,
        /// The link's candidates, in rising order.
        found: Vec<usize>,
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
    /// The link has no record, and records are required.
    Unrecorded,
    /// The link's first line holds the recorded text, its lines are not the recorded ones, and
    /// the recorded lines stand whole at another place.
    RecordedElsewhere {
        /// The first line the fragment names.
        first: usize,
        /// The last line the fragment names.
        last: usize,
        /// The link's exact candidates, in rising order, one at least: where the recorded lines
        /// stand whole.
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
    /// The changed links, in the same order.
    pub changed: Vec<Changed>,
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
    /// The settings file is there and can't be used.
    Settings {
        /// The root joined with `doclinks.toml`.
        path: PathBuf,
        /// Why, in one line: the text of the I/O error, the TOML error's `message()`, or
        /// `the file is not UTF-8 text`.
        message: String,
    },
    /// A target of record names a line of its page that no code link starts on.
    NoLinkOnLine {
        /// The page, as given.
        path: PathBuf,
        /// The line named.
        line: usize,
    },
    /// A page could not be written back.
    Write {
        /// The page, as given.
        path: PathBuf,
        /// Why it could not be written.
        source: std::io::Error,
    },
}

/// The reason text, as in `line 8 does not contain "waits"; it is on line 9` (docs/spec.md,
/// "The problems").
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
            Self::BadRecord => f.write_str("the link's title is not its record"),
            Self::MissingFile => f.write_str("no such file"),
            Self::NotText => f.write_str("the file is not UTF-8 text"),
            Self::PastEnd { line, count, found } => {
                // `line` is the first line or the last; when there are candidates, every one is
                // above both, so their order by distance is the same from either.
                let hint = link::hint(*line, found, "the recorded text is on");
                write!(f, "line {line} is past the last line ({count}){hint}")
            }
            Self::Drifted { line, found } => {
                let hint = link::hint(*line, found, "it is on");
                write!(f, "line {line} no longer holds the recorded text{hint}")
            }
            Self::NameNotOnLine { line, name, found } => {
                let hint = link::hint(*line, found, "it is on");
                write!(f, r#"line {line} does not contain "{name}"{hint}"#)
            }
            Self::Unrecorded => f.write_str("the link has no record"),
            Self::RecordedElsewhere { first, last, found } => {
                let hint = link::hint(*first, found, "the recorded lines are at");
                write!(
                    f,
                    "lines {first}-{last} have changed since they were recorded{hint}"
                )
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

/// The changed link's line without its `\n`, as a problem's: `{file}:{line}:{column}: link to
/// {destination}: lines {first}-{last} have changed since they were recorded` (docs/spec.md,
/// "Changed links").
impl fmt::Display for Changed {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self {
            file,
            line,
            column,
            destination,
            first,
            last,
        } = self;
        write!(
            f,
            "{file}:{line}:{column}: link to {destination}: lines {first}-{last} have changed \
             since they were recorded"
        )
    }
}

/// Each problem's line and `\n`, then each changed link's line and `\n`, then
/// `files: {files}, code links: {links}, problems: {problems}, changed: {changed}` and `\n`.
impl fmt::Display for Report {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for problem in &self.problems {
            writeln!(f, "{problem}")?;
        }
        for changed in &self.changed {
            writeln!(f, "{changed}")?;
        }
        writeln!(
            f,
            "files: {}, code links: {}, problems: {}, changed: {}",
            self.files,
            self.links,
            self.problems.len(),
            self.changed.len()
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
            Self::Settings { path, message } => {
                write!(f, "can't read the settings {}: {message}", path.display())
            }
            Self::NoLinkOnLine { path, line } => {
                write!(f, "{} has no code link on line {line}", path.display())
            }
            Self::Write { path, source } => write!(f, "can't write {}: {source}", path.display()),
        }
    }
}

/// The source is always `None`: the text of [`Error::Walk`] and [`Error::Read`] already ends with
/// the wrapped error's, which a reporter that walks the sources would print again. The wrapped
/// error is still in the variant's field.
impl std::error::Error for Error {}
