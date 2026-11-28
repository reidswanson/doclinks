//! Finding the Markdown files under a root (docs/spec.md, "Which files").

use std::path::{Path, PathBuf};

use ignore::{DirEntry, WalkBuilder};

use crate::Error;

/// The Markdown files under `root`, relative to it and sorted by their text with `/` between the
/// parts: every regular file whose extension is exactly `md` that the root's own `.gitignore`
/// files do not exclude, hidden ones included, with no `.git` needed. A directory named `.git` is
/// skipped, and a symbolic link is neither followed nor kept. Never empty.
///
/// # Errors
///
/// The first of these: [`Error::NotADirectory`] when `root` is not a directory, [`Error::Walk`]
/// when the walk fails, and [`Error::NoMarkdown`] when no file is kept.
///
/// # Panics
///
/// If the walk gives a path that is not under `root`, which it never does.
pub fn markdown_files(root: &Path) -> Result<Vec<PathBuf>, Error> {
    // Checked here, so that the result does not rest on what the walk does with such a root.
    let root_is_directory = std::fs::metadata(root).is_ok_and(|metadata| metadata.is_dir());
    if !root_is_directory {
        return Err(Error::NotADirectory {
            path: root.to_path_buf(),
        });
    }
    // Each setting is stated, even a default, so that nothing outside the root's own files (the
    // user's git settings, `.git/info/exclude`, an editor's `.ignore`, a `.gitignore` above the
    // root) changes which files are found.
    let walk = WalkBuilder::new(root)
        .hidden(false)
        .git_ignore(true)
        .require_git(false)
        .parents(false)
        .ignore(false)
        .git_global(false)
        .git_exclude(false)
        .follow_links(false)
        .filter_entry(|entry| !is_git_directory(entry))
        .build();
    let mut files = Vec::new();
    for walked in walk {
        let entry = walked.map_err(Error::Walk)?;
        // The entry's own type, not the file it may point to: a symbolic link is not a file here.
        let is_regular_file = entry
            .file_type()
            .is_some_and(|file_type| file_type.is_file());
        let is_markdown = entry
            .path()
            .extension()
            .is_some_and(|extension| extension == "md");
        if is_regular_file && is_markdown {
            let relative = entry
                .path()
                .strip_prefix(root)
                .expect("the walk gives only paths under its root");
            files.push(relative.to_path_buf());
        }
    }
    if files.is_empty() {
        return Err(Error::NoMarkdown {
            path: root.to_path_buf(),
        });
    }
    // `PathBuf`'s own order compares part by part, which puts `sub/b` before `sub.txt`; as bytes
    // of the text, `.` comes before `/`.
    files.sort_by_cached_key(|file| sort_key(file));
    Ok(files)
}

/// Whether `entry` is a directory named `.git`, which is skipped with all it holds.
fn is_git_directory(entry: &DirEntry) -> bool {
    entry.file_name() == ".git"
        && entry
            .file_type()
            .is_some_and(|file_type| file_type.is_dir())
}

/// The bytes of `file`'s text with `/` between its parts, which the files are sorted by.
fn sort_key(file: &Path) -> Vec<u8> {
    let parts: Vec<&[u8]> = file
        .components()
        .map(|part| part.as_os_str().as_encoded_bytes())
        .collect();
    // `join` on a list of byte slices puts the separator between each pair.
    parts.join(&b'/')
}
