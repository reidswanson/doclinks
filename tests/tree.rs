//! The tests that build a tree of files in a temporary directory and call the library on it:
//! which files the walk keeps, the errors of a root and of a Markdown file, and what a report
//! holds (docs/spec.md, "Which files" and "Running it").

use std::path::{Path, PathBuf};

use doclinks::{Error, Problem, ProblemKind, Report, check_files, check_tree, markdown_files};
use tempfile::TempDir;

/// Writes `bytes` to `path`, creating its parent directories first.
fn write(path: &Path, bytes: impl AsRef<[u8]>) {
    let parent = path.parent().expect("a test's file has a parent directory");
    std::fs::create_dir_all(parent).expect("the parent directory can be created");
    std::fs::write(path, bytes).expect("the file can be written");
}

/// A new, empty temporary directory, removed when the value is dropped.
fn temporary_directory() -> TempDir {
    TempDir::new().expect("a temporary directory can be made")
}

/// A relative path built from its parts, as `relative(&["sub", "b.md"])` for `sub/b.md`.
fn relative(parts: &[&str]) -> PathBuf {
    // `collect` into a `PathBuf` joins the parts with the platform's separator.
    parts.iter().collect()
}

/// `PathBuf`s of the given texts, for the file arguments of `check_files`.
fn paths(texts: &[&str]) -> Vec<PathBuf> {
    texts.iter().map(PathBuf::from).collect()
}

#[test]
fn the_walk_keeps_what_gitignore_does_not_exclude() {
    let temporary = temporary_directory();
    let outer = temporary.path().join("outer");
    let root = outer.join("root");
    // Outside the root: its rule must not apply.
    write(&outer.join(".gitignore"), "*.md");
    write(&root.join(".gitignore"), "ignored/\n*.skip.md\n");
    // Must not un-ignore `ignored/`.
    write(&root.join(".ignore"), "!ignored/");
    for kept_or_not in [
        "a.md",
        "B.md",
        "notes.skip.md",
        "upper.MD",
        "md",
        "ignored/x.md",
        ".hidden/h.md",
        "sub.md",
        "sub/b.md",
        "sub/c.txt",
        "sub/d.md",
        "dir.md/e.md",
    ] {
        write(&root.join(kept_or_not), "x");
    }
    write(&root.join("sub/.gitignore"), "d.md");

    let files = markdown_files(&root).expect("the walk succeeds");

    // As bytes `.` comes before `/`, so `sub.md` is before `sub/b.md`; compared part by part, as
    // `PathBuf` compares, `sub` would come before `sub.md`.
    assert_eq!(
        files,
        vec![
            relative(&[".hidden", "h.md"]),
            relative(&["B.md"]),
            relative(&["a.md"]),
            relative(&["dir.md", "e.md"]),
            relative(&["sub.md"]),
            relative(&["sub", "b.md"]),
        ]
    );
}

#[test]
fn a_git_directory_is_skipped_and_its_exclude_file_is_not_read() {
    let temporary = temporary_directory();
    let root = temporary.path();
    write(&root.join(".git/g.md"), "x");
    write(&root.join(".git/info/exclude"), "a.md");
    write(&root.join(".gitignore"), "b.md");
    write(&root.join("a.md"), "x");
    write(&root.join("b.md"), "x");

    let files = markdown_files(root).expect("the walk succeeds");

    assert_eq!(files, vec![relative(&["a.md"])]);
}

/// Asserts that `result` is `Err(Error::NotADirectory)` naming `root`, with its text and no
/// source.
fn assert_not_a_directory<T: std::fmt::Debug>(result: Result<T, Error>, root: &Path) {
    let error = result.expect_err("a root that is not a directory is an error");
    // `matches!` is true when the value fits the pattern; `if` adds a condition on what it binds.
    assert!(
        matches!(&error, Error::NotADirectory { path } if path == root),
        "{error:?}"
    );
    assert_eq!(
        error.to_string(),
        format!("{} is not a directory", root.display())
    );
    // `source` is a method of the trait `std::error::Error`, named in full beside the crate's
    // own `Error`.
    assert!(std::error::Error::source(&error).is_none());
}

#[test]
fn a_root_that_is_not_a_directory_is_an_error() {
    let temporary = temporary_directory();
    let absent = temporary.path().join("absent");
    let file = temporary.path().join("file.md");
    write(&file, "x");

    for root in [absent, file] {
        assert_not_a_directory(markdown_files(&root), &root);
        assert_not_a_directory(check_tree(&root), &root);

        // `check_files` does not look at the root: with no files it reads nothing, and a file
        // under a root that is not a directory can't be read.
        let report = check_files(&root, &[]).expect("no files is no error, whatever the root");
        assert_eq!(
            report,
            Report {
                files: 0,
                links: 0,
                problems: vec![],
            }
        );
        let error = check_files(&root, &paths(&["x.md"])).expect_err("the file can't be read");
        assert!(
            matches!(&error, Error::Read { path, .. } if path == Path::new("x.md")),
            "{error:?}"
        );
    }
}

/// Asserts that `result` is `Err(Error::NoMarkdown)` naming `root`, with its text and no source.
fn assert_no_markdown<T: std::fmt::Debug>(result: Result<T, Error>, root: &Path) {
    let error = result.expect_err("a root with no Markdown file is an error");
    assert!(
        matches!(&error, Error::NoMarkdown { path } if path == root),
        "{error:?}"
    );
    assert_eq!(
        error.to_string(),
        format!("no Markdown files under {}", root.display())
    );
    assert!(std::error::Error::source(&error).is_none());
}

#[test]
fn a_root_with_no_markdown_file_is_an_error() {
    let temporary = temporary_directory();
    let empty = temporary.path().join("empty");
    std::fs::create_dir(&empty).expect("the directory can be made");
    let ignored = temporary.path().join("ignored");
    write(&ignored.join("c.txt"), "x");
    write(&ignored.join(".gitignore"), "x.md");
    write(&ignored.join("x.md"), "x");

    for root in [&empty, &ignored] {
        assert_no_markdown(markdown_files(root), root);
        assert_no_markdown(check_tree(root), root);
    }

    let report = check_files(&empty, &[]).expect("no files is no error");
    assert_eq!(
        report,
        Report {
            files: 0,
            links: 0,
            problems: vec![],
        }
    );
    assert_eq!(report.to_string(), "files: 0, code links: 0, problems: 0\n");
}

#[test]
fn a_target_that_is_not_utf8_is_a_problem() {
    let temporary = temporary_directory();
    let root = temporary.path();
    write(&root.join("code/raw.bin"), [0x66, 0xFF, 0x0A]);
    write(
        &root.join("page.md"),
        "[`f`](code/raw.bin#L1)\n[`f`](code/raw.bin#L5)\n",
    );

    let report = check_files(root, &paths(&["page.md"])).expect("the check succeeds");

    let first_problem = Problem {
        file: "page.md".to_string(),
        line: 1,
        column: 1,
        destination: "code/raw.bin#L1".to_string(),
        kind: ProblemKind::NotText,
    };
    assert_eq!(
        first_problem.to_string(),
        "page.md:1:1: link to code/raw.bin#L1: the file is not UTF-8 text"
    );
    // Line 5 is past the file's one line, but its bytes are checked first. `..first_problem`
    // takes the fields not named from `first_problem`.
    let second_problem = Problem {
        line: 2,
        destination: "code/raw.bin#L5".to_string(),
        ..first_problem.clone()
    };
    assert_eq!(
        report,
        Report {
            files: 1,
            links: 2,
            problems: vec![first_problem, second_problem],
        }
    );
}

#[test]
fn only_a_line_end_ends_a_line() {
    // Whether a `\r` before a `\n` is dropped from the line can't be seen here: it is never a
    // word character, so a name before it is contained either way. What is seen is the count:
    // `\r\n` ends one line, not two, and a `\r` alone ends none.
    let temporary = temporary_directory();
    let root = temporary.path();
    write(&root.join("code/crlf.txt"), "one\r\ntwo\r\n");
    write(&root.join("code/cr.txt"), "one\rtwo\n");
    write(
        &root.join("page.md"),
        "[`one`](code/crlf.txt#L1)\n[`two`](code/crlf.txt#L2)\n[`two`](code/crlf.txt#L3)\n\
         [`two`](code/cr.txt#L2)\n",
    );

    let report = check_files(root, &paths(&["page.md"])).expect("the check succeeds");

    assert_eq!(report.links, 4);
    assert_eq!(
        report.problems,
        vec![
            Problem {
                file: "page.md".to_string(),
                line: 3,
                column: 1,
                destination: "code/crlf.txt#L3".to_string(),
                kind: ProblemKind::PastEnd { line: 3, count: 2 },
            },
            Problem {
                file: "page.md".to_string(),
                line: 4,
                column: 1,
                destination: "code/cr.txt#L2".to_string(),
                kind: ProblemKind::PastEnd { line: 2, count: 1 },
            },
        ]
    );
}

#[test]
fn a_markdown_file_that_is_not_utf8_is_an_error() {
    let temporary = temporary_directory();
    let root = temporary.path();
    write(&root.join("page.md"), [0xFF, 0x0A]);

    let error = check_files(root, &paths(&["page.md"])).expect_err("the page is not UTF-8");

    assert!(
        matches!(&error, Error::NotUtf8 { path } if path == Path::new("page.md")),
        "{error:?}"
    );
    assert_eq!(error.to_string(), "page.md is not UTF-8 text");
    assert!(std::error::Error::source(&error).is_none());
}

#[test]
fn the_files_are_read_in_the_order_given_up_to_the_first_error() {
    let temporary = temporary_directory();
    let root = temporary.path();
    write(&root.join("page.md"), [0xFF, 0x0A]);

    // `page.md` first: its error is the one given, and `absent.md` is not read.
    let first_error = check_files(root, &paths(&["page.md", "absent.md"]))
        .expect_err("the first page is not UTF-8");
    assert!(
        matches!(&first_error, Error::NotUtf8 { path } if path == Path::new("page.md")),
        "{first_error:?}"
    );

    // `absent.md` first: its error is the one given.
    let second_error = check_files(root, &paths(&["absent.md", "page.md"]))
        .expect_err("the first page does not exist");
    assert!(
        matches!(&second_error, Error::Read { path, .. } if path == Path::new("absent.md")),
        "{second_error:?}"
    );
}

#[test]
fn a_markdown_file_that_is_missing_is_an_error() {
    let temporary = temporary_directory();
    let root = temporary.path();

    let error = check_files(root, &paths(&["absent.md"])).expect_err("the page does not exist");

    // `..` in a struct pattern leaves the other fields unnamed.
    assert!(
        matches!(&error, Error::Read { path, .. } if path == Path::new("absent.md")),
        "{error:?}"
    );
    let text = error.to_string();
    assert!(text.starts_with("can't read absent.md: "), "{text}");
    // The cause is in the text already, so it is not given again as the source.
    assert!(std::error::Error::source(&error).is_none());
}

/// Writes the tree of `a_tree_is_checked_in_the_order_of_its_files` under `root`: three pages,
/// two of whose links name `gone`, which is not on line 1 of `code.txt`.
fn write_tree_of_three_pages(root: &Path) {
    write(&root.join("b.md"), "[`gone`](code.txt#L1)\n");
    write(
        &root.join("a/z.md"),
        "[`gone`](../code.txt#L1)\n[`here`](../code.txt#L1)\n",
    );
    write(&root.join("plain.md"), "no links\n");
    write(&root.join("code.txt"), "here\n");
}

/// The problem of a link to `destination`, at the start of line 1 of `file`, whose name `gone`
/// is on no line of its target.
fn gone_problem(file: &str, destination: &str) -> Problem {
    Problem {
        file: file.to_string(),
        line: 1,
        column: 1,
        destination: destination.to_string(),
        kind: ProblemKind::NameNotOnLine {
            line: 1,
            name: "gone".to_string(),
            found: vec![],
        },
    }
}

#[test]
fn a_tree_is_checked_in_the_order_of_its_files() {
    let temporary = temporary_directory();
    let root = temporary.path();
    write_tree_of_three_pages(root);

    let report = check_tree(root).expect("the check succeeds");

    assert_eq!(
        report,
        Report {
            files: 3,
            links: 3,
            problems: vec![
                gone_problem("a/z.md", "../code.txt#L1"),
                gone_problem("b.md", "code.txt#L1"),
            ],
        }
    );
    assert_eq!(
        report.to_string(),
        "a/z.md:1:1: link to ../code.txt#L1: line 1 does not contain \"gone\"\n\
         b.md:1:1: link to code.txt#L1: line 1 does not contain \"gone\"\n\
         files: 3, code links: 3, problems: 2\n"
    );
}

#[test]
fn a_file_given_twice_is_counted_twice() {
    let temporary = temporary_directory();
    let root = temporary.path();
    write_tree_of_three_pages(root);

    let report = check_files(root, &paths(&["b.md", "b.md"])).expect("the check succeeds");

    assert_eq!(
        report,
        Report {
            files: 2,
            links: 2,
            problems: vec![
                gone_problem("b.md", "code.txt#L1"),
                gone_problem("b.md", "code.txt#L1"),
            ],
        }
    );
}

#[test]
fn a_target_may_be_outside_the_root() {
    let temporary = temporary_directory();
    let root = temporary.path().join("root");
    write(&root.join("page.md"), "[`here`](../code.txt#L1)\n");
    write(&temporary.path().join("code.txt"), "here\n");

    let report = check_files(&root, &paths(&["page.md"])).expect("the check succeeds");

    assert_eq!(report.links, 1);
    assert_eq!(report.problems, vec![]);
}

// `#[cfg(unix)]` compiles the test only where `std::os::unix` exists.
#[cfg(unix)]
#[test]
fn a_symbolic_link_is_not_kept() {
    use std::os::unix::fs::symlink;

    let temporary = temporary_directory();
    let root = temporary.path().join("root");
    let beside = temporary.path().join("beside");
    write(&root.join("a.md"), "x");
    write(&beside.join("c.md"), "x");
    // `symlink(original, link)` makes `link` point at `original`.
    symlink(root.join("a.md"), root.join("link.md")).expect("the link can be made");
    symlink(&beside, root.join("linked")).expect("the link can be made");

    let files = markdown_files(&root).expect("the walk succeeds");

    assert_eq!(files, vec![relative(&["a.md"])]);
}

#[test]
fn a_file_is_written_as_it_was_given() {
    let temporary = temporary_directory();
    let root = temporary.path();
    write(&root.join("page.md"), "[`gone`](code.txt#L1)\n");
    write(&root.join("code.txt"), "here\n");

    let absolute = root.join("page.md");
    // `from_ref` views one value as a slice of one, with no copy.
    let absolute_report =
        check_files(root, std::slice::from_ref(&absolute)).expect("the check succeeds");
    // A file's text has `/` where the platform's separator is (docs/spec.md, "Running
    // it"); on Unix the separator is `/`, and the replacement changes nothing.
    let absolute_text = absolute
        .to_string_lossy()
        .replace(std::path::MAIN_SEPARATOR, "/");
    // The whole problem is compared, so that its kind shows the target was found beside the
    // page, whichever way the page was named.
    assert_eq!(
        absolute_report.problems,
        vec![gone_problem(&absolute_text, "code.txt#L1")]
    );

    let dotted_report = check_files(root, &paths(&["./page.md"])).expect("the check succeeds");
    assert_eq!(
        dotted_report.problems,
        vec![gone_problem("./page.md", "code.txt#L1")]
    );
}
