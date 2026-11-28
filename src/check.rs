//! One code link against the file system, and the public functions that check files and trees
//! (docs/spec.md, "What is checked").

use std::path::{MAIN_SEPARATOR, Path, PathBuf};

use crate::link::{CodeLink, code_links, contains_name, line_range, position, sought_name};
use crate::{Error, Problem, ProblemKind, Report, markdown_files};

/// The problem with `link`, found in the Markdown file `file` (relative to `root`), if any.
///
/// # Errors
///
/// [`Error::Read`] when the target is a regular file that can't be read.
pub(crate) fn check_link(
    root: &Path,
    file: &Path,
    link: &CodeLink,
) -> Result<Option<ProblemKind>, Error> {
    // The checks in their order; the first that applies is the link's one problem.
    let range = match line_range(&link.fragment) {
        Ok(range) => range,
        Err(kind) => return Ok(Some(kind)),
    };
    let Some(code_text) = &link.code_text else {
        return Ok(Some(ProblemKind::TextNotCode));
    };
    let name = sought_name(code_text);
    if name.is_empty() {
        return Ok(Some(ProblemKind::EmptyName));
    }
    let target = target_path(root, file, &link.path);
    let is_regular_file = std::fs::metadata(&target).is_ok_and(|metadata| metadata.is_file());
    if !is_regular_file {
        return Ok(Some(ProblemKind::MissingFile));
    }
    let bytes = std::fs::read(&target).map_err(|source| Error::Read {
        path: target,
        source,
    })?;
    let Ok(text) = String::from_utf8(bytes) else {
        return Ok(Some(ProblemKind::NotText));
    };
    // `str::lines` splits at `\n`, drops a `\r` before it, and counts a last line with no `\n`.
    let lines: Vec<&str> = text.lines().collect();
    let count = lines.len();
    if range.first > count {
        return Ok(Some(ProblemKind::PastEnd {
            line: range.first,
            count,
        }));
    }
    if range.last > count {
        return Ok(Some(ProblemKind::PastEnd {
            line: range.last,
            count,
        }));
    }
    if contains_name(lines[range.first - 1], name) {
        return Ok(None);
    }
    let found = (1..=count)
        .filter(|&number| contains_name(lines[number - 1], name))
        .collect();
    Ok(Some(ProblemKind::NameNotOnLine {
        line: range.first,
        name: name.to_string(),
        found,
    }))
}

/// The file a code link's `path` names, found in the Markdown file `file`: below the root when
/// `path` starts with `/`, and beside `file` otherwise. `..` is kept, so the target may be outside
/// the root.
fn target_path(root: &Path, file: &Path, path: &str) -> PathBuf {
    match path.strip_prefix('/') {
        Some(below_root) => root.join(below_root),
        // `parent` is `None` only for a root or the empty path, which name no readable file; the
        // empty path stands in for it.
        None => root.join(file.parent().unwrap_or(Path::new(""))).join(path),
    }
}

/// `file` as text, with `/` where the platform's separator is, and nothing else changed.
fn file_text(file: &Path) -> String {
    file.to_string_lossy().replace(MAIN_SEPARATOR, "/")
}

/// The text of the Markdown file `file`, relative to `root`.
///
/// # Errors
///
/// [`Error::Read`] when it can't be read, and [`Error::NotUtf8`] when it is not UTF-8.
fn read_markdown(root: &Path, file: &Path) -> Result<String, Error> {
    let bytes = std::fs::read(root.join(file)).map_err(|source| Error::Read {
        path: file.to_path_buf(),
        source,
    })?;
    String::from_utf8(bytes).map_err(|_| Error::NotUtf8 {
        path: file.to_path_buf(),
    })
}

/// Checks the code links of `files`, each a path relative to `root`, read in the order given; a
/// file given twice is read and counted twice. Any file is checked, whatever its extension, and
/// the root itself is not looked at: with no files, the report is empty.
///
/// # Errors
///
/// The first of these, in the order of the files: [`Error::Read`] when a file, or a target that is
/// a regular file, can't be read, and [`Error::NotUtf8`] when a file is not UTF-8.
pub fn check_files(root: &Path, files: &[PathBuf]) -> Result<Report, Error> {
    let mut report = Report {
        files: 0,
        links: 0,
        problems: Vec::new(),
    };
    for file in files {
        let markdown = read_markdown(root, file)?;
        report.files += 1;
        for link in code_links(&markdown) {
            report.links += 1;
            if let Some(kind) = check_link(root, file, &link)? {
                let (line, column) = position(&markdown, link.offset);
                report.problems.push(Problem {
                    file: file_text(file),
                    line,
                    column,
                    destination: link.destination,
                    kind,
                });
            }
        }
    }
    Ok(report)
}

/// Checks the code links of every Markdown file under `root`:
/// `check_files(root, &markdown_files(root)?)`.
///
/// # Errors
///
/// Those of [`markdown_files`](crate::markdown_files), then those of [`check_files`].
pub fn check_tree(root: &Path) -> Result<Report, Error> {
    check_files(root, &markdown_files(root)?)
}
