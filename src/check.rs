//! One code link against the file system, and the public functions that check files and trees
//! under [`Options`]: a link's form, its record, its target, and its name, each in the order of
//! docs/spec.md, "The problems"; and whether a link with no problem has changed since it was
//! recorded (docs/spec.md, "Changed links").

use std::path::{MAIN_SEPARATOR, Path, PathBuf};

use crate::link::{CodeLink, code_links, contains_name, line_range, position, sought_name};
use crate::record::{candidates, hash, is_exact, read_record, record_now};
use crate::{
    Changed, Error, NameRule, Options, Problem, ProblemKind, Records, Report, markdown_files,
};

/// What the check of one code link found.
pub(crate) enum Verdict {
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
        /// The link's exact candidates, in rising order.
        found: Vec<usize>,
    },
}

/// What `link`, found in the Markdown file `file` (relative to `root`), is under `options`.
///
/// # Errors
///
/// [`Error::Read`] when the target is a regular file that can't be read.
pub(crate) fn check_link(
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
    // With the name rule `off`, the text is not looked at.
    let name = match (options.name, &link.code_text) {
        (NameRule::Off, _) => None,
        (NameRule::FirstLine, None) => return problem(ProblemKind::TextNotCode),
        (NameRule::FirstLine, Some(code_text)) => {
            let name = sought_name(code_text);
            if name.is_empty() {
                return problem(ProblemKind::EmptyName);
            }
            Some(name)
        }
    };
    let record = match read_record(&link.title, &range) {
        Ok(record) => record,
        Err(kind) => return problem(kind),
    };
    let target = target_path(root, file, &link.path);
    let is_regular_file = std::fs::metadata(&target).is_ok_and(|metadata| metadata.is_file());
    if !is_regular_file {
        return problem(ProblemKind::MissingFile);
    }
    let bytes = std::fs::read(&target).map_err(|source| Error::Read {
        path: target,
        source,
    })?;
    let Ok(text) = String::from_utf8(bytes) else {
        return problem(ProblemKind::NotText);
    };
    // A byte order mark at the start is no part of line 1 (docs/spec.md, "The form"), so that one
    // added or dropped by an editor leaves line 1's hash as it was.
    let text = text.strip_prefix('\u{feff}').unwrap_or(&text);
    // `str::lines` splits at `\n`, drops a `\r` before it, and counts a last line with no `\n`.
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
    let exact = candidates(&lines, &range, record.first)
        .into_iter()
        .filter(|&candidate| is_exact(&lines, &range, &record, candidate))
        .collect();
    Ok(Verdict::Changed {
        first: range.first,
        last: range.last,
        found: exact,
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
                Verdict::Changed { first, last, found } => report.changed.push(Changed {
                    file: file_text(file),
                    line,
                    column,
                    destination: link.destination,
                    first,
                    last,
                    found,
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
