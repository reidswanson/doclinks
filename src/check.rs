//! One code link against the file system, and the public functions that check files and trees
//! under [`Options`]: a link's form, its record, its target, and its name, each in the order of
//! docs/spec.md, "The problems"; and whether a link with no problem has changed since it was
//! recorded (docs/spec.md, "Changed links").

use std::path::{MAIN_SEPARATOR, Path, PathBuf};

use crate::link::{CodeLink, code_links, contains_name, line_range, position, sought_name};
use crate::record::{candidates, exact_candidates, hash, read_record, record_now};
use crate::{
    Changed, Error, NameRule, Options, Problem, ProblemKind, Records, Report, markdown_files,
};

/// What the check of one code link found.
enum Verdict {
    /// The link is right.
    Right,
    /// The link has this problem.
    Problem(ProblemKind),
    /// The link has no problem, and its lines are not the recorded ones (docs/spec.md,
    /// "Changed links").
    Changed {
        /// The first line the fragment names.
        first: usize,
        /// The last line the fragment names.
        last: usize,
    },
}

/// The name that `link`'s text asks for under `options`, or `None` with the name rule `off`,
/// where the text is not looked at.
///
/// # Errors
///
/// The kind of row 3 or 4 of docs/spec.md, "The problems": the text is not one code span, or its
/// name is empty.
pub(crate) fn name_sought(link: &CodeLink, options: Options) -> Result<Option<&str>, ProblemKind> {
    match (options.name, &link.code_text) {
        (NameRule::Off, _) => Ok(None),
        (NameRule::FirstLine, None) => Err(ProblemKind::TextNotCode),
        (NameRule::FirstLine, Some(code_text)) => {
            let name = sought_name(code_text);
            if name.is_empty() {
                Err(ProblemKind::EmptyName)
            } else {
                Ok(Some(name))
            }
        }
    }
}

/// The text of the file that a code link's `path` names, found in the Markdown file `file`,
/// without a byte order mark at its start, which is no part of line 1 (docs/spec.md, "The form");
/// or the kind of row 6 or 7 of docs/spec.md, "The problems", when it is not a regular file or
/// not UTF-8 text. Its lines are `str::lines`', which splits at `\n`, drops a `\r` before it, and
/// counts a last line with no `\n`.
///
/// # Errors
///
/// [`Error::Read`] when the target is a regular file that can't be read.
pub(crate) fn target_text(
    root: &Path,
    file: &Path,
    path: &str,
) -> Result<Result<String, ProblemKind>, Error> {
    let target = target_path(root, file, path);
    let is_regular_file = std::fs::metadata(&target).is_ok_and(|metadata| metadata.is_file());
    if !is_regular_file {
        return Ok(Err(ProblemKind::MissingFile));
    }
    let bytes = std::fs::read(&target).map_err(|source| Error::Read {
        path: target,
        source,
    })?;
    let Ok(text) = String::from_utf8(bytes) else {
        return Ok(Err(ProblemKind::NotText));
    };
    Ok(Ok(match text.strip_prefix('\u{feff}') {
        Some(without_mark) => without_mark.to_owned(),
        None => text,
    }))
}

/// What `link`, found in the Markdown file `file` (relative to `root`), is under `options`.
///
/// # Errors
///
/// [`Error::Read`] when the target is a regular file that can't be read.
fn check_link(
    root: &Path,
    file: &Path,
    link: &CodeLink,
    options: Options,
) -> Result<Verdict, Error> {
    // The checks in the order of docs/spec.md, "The problems"; the first that applies is the
    // link's one problem.
    let problem = |kind| Ok(Verdict::Problem(kind));
    let range = match line_range(&link.fragment) {
        Ok(range) => range,
        Err(kind) => return problem(kind),
    };
    let name = match name_sought(link, options) {
        Ok(name) => name,
        Err(kind) => return problem(kind),
    };
    let record = match read_record(&link.title, &range) {
        Ok(record) => record,
        Err(kind) => return problem(kind),
    };
    let text = match target_text(root, file, &link.path)? {
        Ok(text) => text,
        Err(kind) => return problem(kind),
    };
    let lines: Vec<&str> = text.lines().collect();
    let count = lines.len();
    let first_line = lines.get(range.first - 1);
    // Whether the link has a record and its first line does not hold the recorded text: it is
    // past the end, or its hash is not the record's first hash. Only then are its candidates
    // looked for, for the hint of row 8 or of row 9.
    let off_record =
        record.is_some_and(|record| first_line.is_none_or(|&line| hash(line) != record.first));
    let found = match record {
        Some(record) if off_record => candidates(&lines, &range, record.first),
        _ => Vec::new(),
    };
    let Some(&first_line) = first_line else {
        return problem(ProblemKind::PastEnd {
            line: range.first,
            count,
            found,
        });
    };
    if range.last > count {
        return problem(ProblemKind::PastEnd {
            line: range.last,
            count,
            found,
        });
    }
    // Every line of the link is in the file now, so being off the record is row 9's condition.
    if off_record {
        return problem(ProblemKind::Drifted {
            line: range.first,
            found,
        });
    }
    if let Some(name) = name
        && !contains_name(first_line, name)
    {
        let found = (1..=count)
            .filter(|&number| contains_name(lines[number - 1], name))
            .collect();
        return problem(ProblemKind::NameNotOnLine {
            line: range.first,
            name: name.to_string(),
            found,
        });
    }
    let Some(record) = record else {
        return Ok(match options.records {
            Records::Required => Verdict::Problem(ProblemKind::Unrecorded),
            Records::Optional => Verdict::Right,
        });
    };
    // The title is its record now: the first hashes already agree, so this compares the range
    // hashes, and a link that covers one line, with none, is never changed.
    if record == record_now(&lines, &range) {
        return Ok(Verdict::Right);
    }
    // Row 12: the lines are not the recorded ones, and the recorded ones stand whole elsewhere,
    // so the link may be on another item's lines.
    let exact = exact_candidates(&lines, &range, &record);
    if !exact.is_empty() {
        return problem(ProblemKind::RecordedElsewhere {
            first: range.first,
            last: range.last,
            found: exact,
        });
    }
    Ok(Verdict::Changed {
        first: range.first,
        last: range.last,
    })
}

/// The file a code link's `path` names, found in the Markdown file `file`: below the root when
/// `path` starts with `/`, and beside `file` otherwise. `..` is kept, so the target may be outside
/// the root.
pub(crate) fn target_path(root: &Path, file: &Path, path: &str) -> PathBuf {
    match path.strip_prefix('/') {
        Some(below_root) => root.join(below_root),
        // `parent` is `None` only for a root or the empty path, which name no readable file; the
        // empty path stands in for it.
        None => root.join(file.parent().unwrap_or(Path::new(""))).join(path),
    }
}

/// `file` as text, with `/` where the platform's separator is, and nothing else changed.
pub(crate) fn file_text(file: &Path) -> String {
    file.to_string_lossy().replace(MAIN_SEPARATOR, "/")
}

/// The text of the Markdown file `file`, relative to `root`.
///
/// # Errors
///
/// [`Error::Read`] when it can't be read, and [`Error::NotUtf8`] when it is not UTF-8.
pub(crate) fn read_markdown(root: &Path, file: &Path) -> Result<String, Error> {
    let bytes = std::fs::read(root.join(file)).map_err(|source| Error::Read {
        path: file.to_path_buf(),
        source,
    })?;
    String::from_utf8(bytes).map_err(|_| Error::NotUtf8 {
        path: file.to_path_buf(),
    })
}

/// Checks the code links of `files` under `options`, each a path relative to `root`, read in the
/// order given; a file given twice is read and counted twice. Any file is checked, whatever its
/// extension, and the root itself is not looked at: with no files, the report is empty.
///
/// # Errors
///
/// The first of these, in the order of the files: [`Error::Read`] when a file, or a target that is
/// a regular file, can't be read, and [`Error::NotUtf8`] when a file is not UTF-8.
pub fn check_files(root: &Path, files: &[PathBuf], options: &Options) -> Result<Report, Error> {
    let mut report = Report {
        files: 0,
        links: 0,
        problems: Vec::new(),
        changed: Vec::new(),
    };
    for file in files {
        let markdown = read_markdown(root, file)?;
        report.files += 1;
        for link in code_links(&markdown) {
            report.links += 1;
            let verdict = check_link(root, file, &link, *options)?;
            let (line, column) = position(&markdown, link.offset);
            match verdict {
                Verdict::Right => {}
                Verdict::Problem(kind) => report.problems.push(Problem {
                    file: file_text(file),
                    line,
                    column,
                    destination: link.destination,
                    kind,
                }),
                Verdict::Changed { first, last } => report.changed.push(Changed {
                    file: file_text(file),
                    line,
                    column,
                    destination: link.destination,
                    first,
                    last,
                }),
            }
        }
    }
    Ok(report)
}

/// Checks the code links of every Markdown file under `root` under `options`:
/// `check_files(root, &markdown_files(root)?, options)`.
///
/// # Errors
///
/// Those of [`markdown_files`](crate::markdown_files), then those of [`check_files`].
pub fn check_tree(root: &Path, options: &Options) -> Result<Report, Error> {
    check_files(root, &markdown_files(root)?, options)
}
