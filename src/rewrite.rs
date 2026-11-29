//! Rewriting links in pages: fix puts a link that moved back on its recorded lines, and record
//! gives a link its record now (docs/spec.md, "Fixing and recording").

use std::fmt;
use std::ops::Range;
use std::path::{Path, PathBuf};

use crate::check::{file_text, read_markdown, target_path};
use crate::link::{CodeLink, code_links, contains_name, line_range, position, sought_name};
use crate::record::{candidates, hash, is_exact, other_form_first, read_record, record_now};
use crate::{Error, NameRule, Options, markdown_files};

/// One link an operation acted on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rewrite {
    /// The page, as `Problem::file`.
    pub file: String,
    /// The link's line in the page before it was rewritten, from 1.
    pub line: usize,
    /// The link's column in that line, in `char`s, from 1.
    pub column: usize,
    /// The link's destination before it was rewritten.
    pub destination: String,
    /// What the operation meant to do.
    pub action: Action,
    /// Whether it was done: `false` when the link could not be rewritten, and is as it was.
    pub written: bool,
}

/// What an operation does to a link.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    /// The fragment is rewritten.
    Moved {
        /// The new fragment, without its `#`, as `L241-L256`.
        fragment: String,
        /// Whether the move is changed: the lines at the new place are not the recorded ones.
        changed: bool,
    },
    /// The title is rewritten.
    Recorded {
        /// The new title.
        record: String,
        /// What the link was before.
        was: Was,
    },
}

/// What a link was before record gave it a title (docs/spec.md, "Record").
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Was {
    /// Its title was empty, or a record of the other form.
    Unrecorded,
    /// It had a record with its first line's hash, and its lines had changed.
    Changed,
    /// It had a record without its first line's hash, and no candidate.
    Drifted,
}

/// A page to record: all of its links, or those that start on one line of it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecordTarget {
    /// The page, a path relative to the root.
    pub file: PathBuf,
    /// The line of the page, from 1, or `None` for every line.
    pub line: Option<usize>,
}

/// The rewrite's line without its `\n`: `{file}:{line}:{column}: link to {destination}: {action}`
/// (docs/spec.md, "Fixing and recording").
impl fmt::Display for Rewrite {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self {
            file,
            line,
            column,
            destination,
            action,
            written,
        } = self;
        write!(f, "{file}:{line}:{column}: link to {destination}: ")?;
        // docs/spec.md, "Running it": the table of what is listed for each link acted on.
        match action {
            Action::Moved { fragment, changed } => {
                if *written {
                    write!(f, "moved to #{fragment}")?;
                } else {
                    write!(f, "not rewritten; it moved to #{fragment}")?;
                }
                if *changed {
                    write!(f, ", changed")?;
                }
                Ok(())
            }
            // A title that is not rewritten is listed without what the link was.
            Action::Recorded { record, .. } if !*written => {
                write!(f, "not rewritten; its record is \"{record}\"")
            }
            Action::Recorded { record, was } => {
                write!(f, "recorded \"{record}\"")?;
                match was {
                    Was::Unrecorded => Ok(()),
                    Was::Changed => write!(f, ", was changed"),
                    Was::Drifted => write!(f, ", was drifted"),
                }
            }
        }
    }
}

/// Fixes the links of `files` (docs/spec.md, "Fix"), each a path relative to `root`, in the order
/// given. It takes no `Options`, since fix reads no setting.
///
/// # Errors
///
/// Those of [`check_files`](crate::check_files), each found before any page is written; then
/// [`Error::Write`] when a page can't be written, and the pages written before it stay rewritten.
pub fn fix_files(root: &Path, files: &[PathBuf]) -> Result<Vec<Rewrite>, Error> {
    let mut pages = Pages::default();
    let mut rewrites = Vec::new();
    for file in files {
        let page_rewrites = pages.rewrite(root, file, |_, links, index| {
            fix_action(root, file, links, index)
        })?;
        rewrites.extend(page_rewrites);
    }
    pages.write(root)?;
    Ok(rewrites)
}

/// `fix_files(root, &markdown_files(root)?)`.
///
/// # Errors
///
/// Those of [`markdown_files`](crate::markdown_files) and [`fix_files`].
pub fn fix_tree(root: &Path) -> Result<Vec<Rewrite>, Error> {
    fix_files(root, &markdown_files(root)?)
}

/// Records the links in `targets` (docs/spec.md, "Record"), in the order given, under `options`,
/// whose name rule decides which links have a problem.
///
/// # Errors
///
/// [`Error::NoLinkOnLine`] for the first target whose line has no code link, and
/// [`Error::Read`] or [`Error::NotUtf8`] for a target's page, before any other error; then
/// [`Error::Read`] for a file a link names that can't be read, as for
/// [`check_files`](crate::check_files). Each is found before any page is written. Then
/// [`Error::Write`] when a page can't be written, and the pages written before it stay rewritten.
pub fn record_files(
    root: &Path,
    targets: &[RecordTarget],
    options: &Options,
) -> Result<Vec<Rewrite>, Error> {
    // docs/spec.md, "Record": every target's page is read, and its line looked for, before any
    // page is written, so that a mistyped line leaves no page rewritten.
    for target in targets {
        let markdown = read_markdown(root, &target.file)?;
        if let Some(line) = target.line
            && !code_links(&markdown)
                .iter()
                .any(|link| line_of(&markdown, link) == line)
        {
            return Err(Error::NoLinkOnLine {
                path: target.file.clone(),
                line,
            });
        }
    }
    let mut pages = Pages::default();
    let mut rewrites = Vec::new();
    for target in targets {
        let page_rewrites = pages.rewrite(root, &target.file, |markdown, links, index| {
            let link = &links[index];
            let in_target = target
                .line
                .is_none_or(|line| line_of(markdown, link) == line);
            if in_target {
                record_action(root, &target.file, link, *options)
            } else {
                Ok(None)
            }
        })?;
        rewrites.extend(page_rewrites);
    }
    pages.write(root)?;
    Ok(rewrites)
}

/// A page an operation has decided, with the edits it kept made to its text in memory.
struct Page {
    /// The page, as it was first given.
    file: PathBuf,
    /// The file the page is, so that two paths of one page, as `a.md` and `./a.md`, are told
    /// from two pages.
    identity: Identity,
    /// The page's text, with every edit kept so far.
    text: String,
    /// Whether an edit was kept, so that the page is to be written.
    edited: bool,
}

/// The pages an operation has decided, in the order they were first given. Every page is decided
/// before any is written, so that an error of reading leaves every page as it was (docs/spec.md,
/// "How a link is rewritten").
#[derive(Default)]
struct Pages(Vec<Page>);

impl Pages {
    /// Decides the page `file`, a path relative to `root`, with `decide`, as [`rewrite_text`]
    /// does, and keeps its edits in memory. A page decided already is decided again on the text
    /// its edits left, so that a page given twice is rewritten the second time as the first left
    /// it.
    ///
    /// # Errors
    ///
    /// Those of reading the page, as for the check, and those of `decide`.
    fn rewrite(
        &mut self,
        root: &Path,
        file: &Path,
        decide: impl FnMut(&str, &[CodeLink], usize) -> Result<Option<Action>, Error>,
    ) -> Result<Vec<Rewrite>, Error> {
        let identity = Identity::of(root.join(file));
        if !self.0.iter().any(|page| page.identity == identity) {
            let text = read_markdown(root, file)?;
            self.0.push(Page {
                file: file.to_path_buf(),
                identity: identity.clone(),
                text,
                edited: false,
            });
        }
        let page = self
            .0
            .iter_mut()
            .find(|page| page.identity == identity)
            .expect("the page was just found or added");
        let (edited, rewrites) = rewrite_text(&page.text, file, decide)?;
        if let Some(edited) = edited {
            page.text = edited;
            page.edited = true;
        }
        Ok(rewrites)
    }

    /// Writes each page with an edit kept, under `root`, in the order the pages were first
    /// given, with `std::fs::write`.
    ///
    /// # Errors
    ///
    /// [`Error::Write`] for the first page that can't be written; the pages before it stay
    /// written.
    fn write(self, root: &Path) -> Result<(), Error> {
        for page in self.0.into_iter().filter(|page| page.edited) {
            std::fs::write(root.join(&page.file), &page.text).map_err(|source| Error::Write {
                path: page.file,
                source,
            })?;
        }
        Ok(())
    }
}

/// What tells one page from another: two paths are one page when they name the same file
/// (docs/spec.md, "How a link is rewritten").
#[derive(Debug, Clone, PartialEq, Eq)]
enum Identity {
    /// The file's device and inode, on Unix, so that two hard links of a file are one page, and
    /// so are a symbolic link and the file it names.
    #[cfg(unix)]
    File {
        /// The device the file is on.
        device: u64,
        /// The file's inode on that device.
        inode: u64,
    },
    /// The path, with symbolic links resolved where it can be: elsewhere, where `std` gives no
    /// file's identity in its stable API, and for a page whose metadata can't be read, whose
    /// error then comes from reading it.
    Path(PathBuf),
}

impl Identity {
    /// The identity of the page at `path`.
    #[cfg(unix)]
    fn of(path: PathBuf) -> Self {
        use std::os::unix::fs::MetadataExt;

        match std::fs::metadata(&path) {
            Ok(metadata) => Self::File {
                device: metadata.dev(),
                inode: metadata.ino(),
            },
            Err(_) => Self::Path(path),
        }
    }

    /// The identity of the page at `path`.
    #[cfg(not(unix))]
    fn of(path: PathBuf) -> Self {
        Self::Path(std::fs::canonicalize(&path).unwrap_or(path))
    }
}

/// The line of the page `markdown` that `link`'s `[` is on, from 1, as the report counts it.
fn line_of(markdown: &str, link: &CodeLink) -> usize {
    position(markdown, link.offset).0
}

/// The text of the file that a code link's `path` names, found in the page `page`, as the check
/// reads it: without a byte order mark at its start (docs/spec.md, "The form"). `None` when it is
/// not a regular file or not UTF-8 text, rows 6 and 7 of docs/spec.md, "The problems".
///
/// # Errors
///
/// [`Error::Read`] when the target is a regular file that can't be read, as for the check.
fn target_text(root: &Path, page: &Path, path: &str) -> Result<Option<String>, Error> {
    let target = target_path(root, page, path);
    let is_regular_file = std::fs::metadata(&target).is_ok_and(|metadata| metadata.is_file());
    if !is_regular_file {
        return Ok(None);
    }
    let bytes = std::fs::read(&target).map_err(|source| Error::Read {
        path: target,
        source,
    })?;
    let Ok(text) = String::from_utf8(bytes) else {
        return Ok(None);
    };
    Ok(Some(match text.strip_prefix('\u{feff}') {
        Some(without_mark) => without_mark.to_owned(),
        None => text,
    }))
}

/// What fix does to the link `links[index]` of the page `page`, or `None` when it does not act
/// on it (docs/spec.md, "Fix"). `links` are all the page's code links, as it was read.
///
/// # Errors
///
/// Those of [`target_text`].
fn fix_action(
    root: &Path,
    page: &Path,
    links: &[CodeLink],
    index: usize,
) -> Result<Option<Action>, Error> {
    let link = &links[index];
    // Rows 1, 2 and 5 of the problems, and a link with no record.
    let Ok(range) = line_range(&link.fragment) else {
        return Ok(None);
    };
    let Ok(Some(record)) = read_record(&link.title, &range) else {
        return Ok(None);
    };
    // Rows 6 and 7.
    let Some(text) = target_text(root, page, &link.path)? else {
        return Ok(None);
    };
    let target_lines: Vec<&str> = text.lines().collect();
    let holds_recorded_text = target_lines
        .get(range.first - 1)
        .is_some_and(|&line| hash(line) == record.first);
    if holds_recorded_text {
        return Ok(None);
    }
    let found = candidates(&target_lines, &range, record.first);
    let exact: Vec<usize> = found
        .iter()
        .copied()
        .filter(|&candidate| is_exact(&target_lines, &range, &record, candidate))
        .collect();
    let (candidate, changed) = match (exact.as_slice(), found.as_slice()) {
        (&[candidate], _) => (candidate, false),
        (&[], &[candidate]) => (candidate, true),
        _ => return Ok(None),
    };
    // A move to an exact candidate of a range is made whether its line is taken or not: its
    // range's hash already says that its lines are the recorded ones.
    let covers_one_line = range.first == range.last;
    if (covers_one_line || changed) && is_taken(links, index, candidate) {
        return Ok(None);
    }
    let fragment = if link.fragment.contains('-') {
        format!("L{candidate}-L{}", candidate + (range.last - range.first))
    } else {
        format!("L{candidate}")
    };
    Ok(Some(Action::Moved { fragment, changed }))
}

/// Whether `candidate` is taken for the link `links[index]`: another of `links`, to which rows 1
/// and 2 of the problems do not apply, has the same path as text and starts on that line
/// (docs/spec.md, "Fix").
fn is_taken(links: &[CodeLink], index: usize, candidate: usize) -> bool {
    let path = &links[index].path;
    links.iter().enumerate().any(|(other_index, other)| {
        other_index != index
            && other.path == *path
            && line_range(&other.fragment).is_ok_and(|range| range.first == candidate)
    })
}

/// What record does to `link`, a link of the page `page` in its target, under `options`, or
/// `None` when it does not act on it (docs/spec.md, "Record").
///
/// # Errors
///
/// Those of [`target_text`].
fn record_action(
    root: &Path,
    page: &Path,
    link: &CodeLink,
    options: Options,
) -> Result<Option<Action>, Error> {
    // The conditions of rows 1 to 4, 6 to 8 and 10 of the problems, in their order. Rows 5 and 9
    // are not among them: a title of the other form and a drift with no candidate are recorded.
    let Ok(range) = line_range(&link.fragment) else {
        return Ok(None);
    };
    let name = match (options.name, &link.code_text) {
        (NameRule::Off, _) => None,
        (NameRule::FirstLine, None) => return Ok(None),
        (NameRule::FirstLine, Some(code_text)) => {
            let name = sought_name(code_text);
            if name.is_empty() {
                return Ok(None);
            }
            Some(name)
        }
    };
    let Some(text) = target_text(root, page, &link.path)? else {
        return Ok(None);
    };
    let target_lines: Vec<&str> = text.lines().collect();
    // Row 8: since `first <= last`, this leaves a first line past the end too. After it, every
    // line of the link is in the file, so its record now is defined.
    if range.last > target_lines.len() {
        return Ok(None);
    }
    let first_line = target_lines[range.first - 1];
    if name.is_some_and(|name| !contains_name(first_line, name)) {
        return Ok(None);
    }
    let first_hash = hash(first_line);
    let was = match read_record(&link.title, &range) {
        Ok(None) => Was::Unrecorded,
        Ok(Some(record)) if record.first == first_hash => Was::Changed,
        Ok(Some(record)) if candidates(&target_lines, &range, record.first).is_empty() => {
            Was::Drifted
        }
        Err(_) if other_form_first(&link.title, &range) == Some(first_hash) => Was::Unrecorded,
        // A record whose text is on another line, a link that has moved and is left for fix; or
        // a title that is no record of either form.
        Ok(Some(_)) | Err(_) => return Ok(None),
    };
    let record = record_now(&target_lines, &range).to_string();
    if record == link.title {
        return Ok(None);
    }
    Ok(Some(Action::Recorded { record, was }))
}

/// Rewrites `markdown`, the text of the page `file`: `decide` gives what the operation does to
/// each of its code links, from the page's text, its code links and the link's index among them,
/// all as the page was read. The edits are made and checked as docs/spec.md, "How a link is
/// rewritten", says. Gives the edited text when an edit was kept, and a [`Rewrite`] for each link
/// acted on, in the page's order.
///
/// # Errors
///
/// Those of `decide`.
fn rewrite_text(
    markdown: &str,
    file: &Path,
    mut decide: impl FnMut(&str, &[CodeLink], usize) -> Result<Option<Action>, Error>,
) -> Result<(Option<String>, Vec<Rewrite>), Error> {
    let links = code_links(markdown);
    // Each link is decided on the page as it was read, before any edit, so that a line is taken
    // or not whatever the order of the edits.
    let mut decided = Vec::new();
    for index in 0..links.len() {
        if let Some(action) = decide(markdown, &links, index)? {
            decided.push((index, action));
        }
    }
    let mut text = markdown.to_owned();
    // The destination and title of each code link of `text`, as the kept edits leave them.
    let mut now: Vec<(String, String)> = links
        .iter()
        .map(|link| (link.destination.clone(), link.title.clone()))
        .collect();
    let mut written = vec![false; decided.len()];
    // From the last link to the first, so that no edit moves the bytes of a link still to come:
    // each link's `offset` and `end`, read from the page, still hold in `text`.
    for (slot, (index, action)) in decided.iter().enumerate().rev() {
        let Some((edited, wanted)) = edit(&text, &links[*index], action) else {
            continue;
        };
        let mut then = now.clone();
        then[*index] = wanted;
        let given: Vec<(String, String)> = code_links(&edited)
            .into_iter()
            .map(|link| (link.destination, link.title))
            .collect();
        // The edit is kept when the new text has the same code links, with the one change meant.
        if given == then {
            text = edited;
            now = then;
            written[slot] = true;
        }
    }
    let edited = written.contains(&true).then_some(text);
    let rewrites = decided
        .into_iter()
        .zip(written)
        .map(|((index, action), written)| {
            let (line, column) = position(markdown, links[index].offset);
            Rewrite {
                file: file_text(file),
                line,
                column,
                destination: links[index].destination.clone(),
                action,
                written,
            }
        })
        .collect();
    Ok((edited, rewrites))
}

/// `text` with `action` made to `link`, and the destination and title the link is then to have;
/// `None` when the link can't be rewritten before any edit is tried (docs/spec.md, "How a link is
/// rewritten"). Every byte of `link` in `text` is as the page was read.
fn edit(text: &str, link: &CodeLink, action: &Action) -> Option<(String, (String, String))> {
    if !link.inline {
        return None;
    }
    let source = &text[link.offset..link.end];
    let needle = format!("#{}", link.fragment);
    let at = link.offset + source.rfind(&needle)?;
    let after_fragment = at + needle.len();
    match action {
        Action::Moved { fragment, .. } => {
            let destination = format!("{}#{fragment}", link.path);
            let edited = spliced(text, at + 1..after_fragment, fragment);
            Some((edited, (destination, link.title.clone())))
        }
        Action::Recorded { record, .. } => {
            let after_source = &text[after_fragment..link.end];
            let (replaced, with) = if link.title.is_empty() {
                // After the `>` of a destination in angle brackets.
                let inserted_at = after_fragment + usize::from(after_source.starts_with('>'));
                (inserted_at..inserted_at, format!(" \"{record}\""))
            } else {
                let title_at = after_fragment + after_source.find(&link.title)?;
                (title_at..title_at + link.title.len(), record.clone())
            };
            let edited = spliced(text, replaced, &with);
            Some((edited, (link.destination.clone(), record.clone())))
        }
    }
}

/// `text` with the bytes of `range` replaced by `with`.
fn spliced(text: &str, range: Range<usize>, with: &str) -> String {
    let mut edited = text.to_owned();
    edited.replace_range(range, with);
    edited
}
