//! The `doclinks` command, run as a program (docs/spec.md, "Running it").
//!
//! The command reads the settings of its root, `doclinks.toml` (docs/spec.md, "The settings"),
//! before it checks. The report goes to standard output, and the exit status is 0 when it has no
//! problem and 1 when it has any; under `--strict` a changed link exits 1 too. A usage error
//! prints `error: …` and the usage line on standard error, a settings file that can't be used or
//! an error of the check prints `error: …` alone there, and each exits 2.
//!
//! With `--fix` or `--record` the command first rewrites the pages and lists a line for each
//! link it acted on, and then checks (docs/spec.md, "Fixing and recording"). Under `--record` a
//! file argument may name a line of its page, as `page.md:2`.
//!
//! `tests/golden/doclinks.toml` sets `records = "optional"`, so that the cases of `valid/` and
//! `errors/`, which have no records, give the same reports run here as in `tests/golden.rs`.

use std::ffi::OsStr;
use std::path::Path;
use std::process::{Command, Output};

use tempfile::TempDir;

/// The golden cases and the files they link to, the root of most tests here.
const GOLDEN: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/golden");

/// The usage line, with its `\n`.
const USAGE: &str = "usage: doclinks [--root <dir>] [--strict] [--fix | --record] [<file>...]\n";

/// The version line, with its `\n`: the same package's version, so the test follows a release.
const VERSION: &str = concat!("doclinks ", env!("CARGO_PKG_VERSION"), "\n");

/// The report of the tree that `stale_link_tree` makes.
const STALE_LINK_REPORT: &str = "a.md:1:1: link to code.txt#L1: line 1 does not contain \"gone\"\n\
                                 files: 1, code links: 1, problems: 1, changed: 0\n";

/// Runs `doclinks` with `args`, its current directory `directory`.
///
/// `S: AsRef<OsStr>` lets the arguments be `&str`s or `&OsStr`s, as `Command::args` does.
fn run_in<S: AsRef<OsStr>>(directory: &Path, args: &[S]) -> Output {
    // Cargo builds the package's binaries for its integration tests and names each one's path
    // in `CARGO_BIN_EXE_<name>`.
    // <https://doc.rust-lang.org/cargo/reference/environment-variables.html#environment-variables-cargo-sets-for-crates>
    Command::new(env!("CARGO_BIN_EXE_doclinks"))
        .args(args)
        .current_dir(directory)
        .output()
        .expect("doclinks runs")
}

/// Runs `doclinks` with `args`, its current directory the crate's.
fn run<S: AsRef<OsStr>>(args: &[S]) -> Output {
    run_in(Path::new(env!("CARGO_MANIFEST_DIR")), args)
}

/// The output's standard output and standard error, as text borrowed from `output`.
fn texts(output: &Output) -> (&str, &str) {
    (
        std::str::from_utf8(&output.stdout).expect("standard output is UTF-8"),
        std::str::from_utf8(&output.stderr).expect("standard error is UTF-8"),
    )
}

/// Checks all three of `output`: its standard output, its standard error and its exit status.
/// `case` names the run in a failure's message.
fn assert_output(output: &Output, case: &str, stdout: &str, stderr: &str, status: i32) {
    let (actual_stdout, actual_stderr) = texts(output);
    assert_eq!(
        actual_stdout, stdout,
        "standard output of {case}; standard error: {actual_stderr}"
    );
    assert_eq!(actual_stderr, stderr, "standard error of {case}");
    assert_eq!(output.status.code(), Some(status), "exit status of {case}");
}

/// Checks that `output` is an error of the check: nothing on standard output, exit status 2, and
/// on standard error one line that starts with `prefix`.
fn assert_check_error(output: &Output, prefix: &str) {
    let (stdout, stderr) = texts(output);
    assert_eq!(stdout, "", "standard output; standard error: {stderr}");
    assert!(
        stderr.starts_with(prefix),
        "{stderr:?} starts with {prefix:?}"
    );
    assert!(stderr.ends_with('\n'), "{stderr:?} ends with a newline");
    // `error: {error}` and its `\n`, with no usage line after it.
    assert_eq!(stderr.lines().count(), 1, "{stderr:?} is one line");
    assert_eq!(
        output.status.code(),
        Some(2),
        "exit status; standard error: {stderr}"
    );
}

/// The text of the golden file `name`, relative to `GOLDEN`.
fn golden_text(name: &str) -> String {
    std::fs::read_to_string(Path::new(GOLDEN).join(name)).expect("the golden file can be read")
}

/// A new temporary directory holding `a.md`, whose one code link names a line of `code.txt`
/// that does not contain its name.
fn stale_link_tree() -> TempDir {
    let directory = TempDir::new().expect("a temporary directory can be made");
    std::fs::write(directory.path().join("a.md"), "[`gone`](code.txt#L1)")
        .expect("a.md can be written");
    std::fs::write(directory.path().join("code.txt"), "here").expect("code.txt can be written");
    directory
}

#[test]
fn a_clean_file_exits_zero() {
    let output = run(&["--root", GOLDEN, "valid/range.case"]);
    let expected = golden_text("valid/range.expected");
    assert_output(&output, "valid/range.case", &expected, "", 0);
}

#[test]
fn a_problem_exits_one() {
    let output = run(&["--root", GOLDEN, "errors/positions.case"]);
    let expected = golden_text("errors/positions.expected");
    assert_output(&output, "errors/positions.case", &expected, "", 1);
}

#[test]
fn the_root_may_follow_the_files() {
    let output = run(&["errors/positions.case", "--root", GOLDEN]);
    let expected = golden_text("errors/positions.expected");
    assert_output(&output, "errors/positions.case", &expected, "", 1);
}

/// The problem lines of the golden file `name`'s report, each with its `\n`, without its summary
/// line.
fn golden_problems(name: &str) -> String {
    let mut problems = String::new();
    for line in golden_text(name).lines() {
        if !line.starts_with("files: ") {
            problems.push_str(line);
            problems.push('\n');
        }
    }
    problems
}

#[test]
fn several_files_are_one_report() {
    // The files are given against their sorted order, and both have problems, so a command that
    // sorted them would print the problems in another order.
    let output = run(&[
        "--root",
        GOLDEN,
        "errors/reversed_range.case",
        "errors/positions.case",
    ]);
    let reversed = golden_problems("errors/reversed_range.expected");
    let positions = golden_problems("errors/positions.expected");
    assert_eq!(
        reversed.lines().count(),
        2,
        "the problems of reversed_range"
    );
    assert_eq!(positions.lines().count(), 3, "the problems of positions");
    let expected =
        format!("{reversed}{positions}files: 2, code links: 6, problems: 5, changed: 0\n");
    assert_output(&output, "two files", &expected, "", 1);
}

#[test]
fn without_files_the_root_is_walked() {
    let tree = stale_link_tree();
    let no_args: [&str; 0] = [];
    let output = run_in(tree.path(), &no_args);
    assert_output(&output, "no arguments", STALE_LINK_REPORT, "", 1);
}

#[test]
fn without_files_a_root_is_walked() {
    let tree = stale_link_tree();
    let output = run(&[OsStr::new("--root"), tree.path().as_os_str()]);
    assert_output(&output, "--root alone", STALE_LINK_REPORT, "", 1);
}

#[test]
fn help_prints_the_usage() {
    let cases: [&[&str]; 6] = [
        &["--help"],
        &["-h"],
        &["--root", "x", "--bogus", "-h"],
        // Help is looked for in every argument, the one after `--root` included.
        &["--root", "--help"],
        // Help is looked for before the version, whichever is given first.
        &["--version", "--help"],
        &["-h", "-V"],
    ];
    for args in cases {
        let output = run(args);
        assert_output(&output, &format!("{args:?}"), USAGE, "", 0);
    }
}

#[test]
fn version_prints_the_version() {
    // docs/spec.md, "Running it": the version is looked for in every argument, as help is.
    let cases: [&[&str]; 7] = [
        &["--version"],
        &["-V"],
        // The argument after `--root` is looked at too.
        &["--root", "--version"],
        // A usage error before it does not win.
        &["--root", "x", "--bogus", "-V"],
        // Nor does `--fix` with `--record`.
        &["--fix", "--record", "--version"],
        // Nor does a `--record` with no file.
        &["--record", "-V"],
        // Nor does a request to check.
        &["page.md", "--strict", "--version"],
    ];
    for args in cases {
        let output = run(args);
        assert_output(&output, &format!("{args:?}"), VERSION, "", 0);
    }
}

#[test]
fn usage_errors() {
    let cases: [(&[&str], &str); 16] = [
        (&["--root"], "--root needs a directory"),
        (&["--root", "a", "--root", "b"], "--root is given twice"),
        // The second `--root` is found to be given twice before its missing value is looked for.
        (&["--root", "a", "--root"], "--root is given twice"),
        (&["--bogus"], "unknown option --bogus"),
        // `--help` is matched whole, not as a prefix.
        (&["--helpx"], "unknown option --helpx"),
        (&["-x", "page.md"], "unknown option -x"),
        // `--strict` is matched whole too.
        (&["--strictly"], "unknown option --strictly"),
        // `--version` and `-V` are matched whole too, and `-v` is not `-V`.
        (&["--versions"], "unknown option --versions"),
        (&["--version=1"], "unknown option --version=1"),
        (&["-v"], "unknown option -v"),
        // Both are usage errors; the first, read left to right, is the one reported.
        (&["--bogus", "--root"], "unknown option --bogus"),
        // Found on reading the second of the two, in either order.
        (
            &["--fix", "--record"],
            "--fix and --record can't be given together",
        ),
        (
            &["--record", "--fix"],
            "--fix and --record can't be given together",
        ),
        // Found after every argument is read.
        (&["--record"], "--record needs a file"),
        (&["--record", "--root", "x"], "--record needs a file"),
        // So it is not reported when another usage error is.
        (&["--record", "--bogus"], "unknown option --bogus"),
    ];
    for (args, problem) in cases {
        let output = run(args);
        let expected = format!("error: {problem}\n{USAGE}");
        assert_output(&output, &format!("{args:?}"), "", &expected, 2);
    }
}

#[test]
fn an_unreadable_file_is_an_error() {
    let output = run(&["--root", GOLDEN, "absent.case"]);
    assert_check_error(&output, "error: can't read absent.case: ");
}

#[test]
fn a_root_that_is_not_a_directory_is_an_error() {
    let directory = TempDir::new().expect("a temporary directory can be made");
    let root = directory.path().join("absent");
    let output = run(&[OsStr::new("--root"), root.as_os_str()]);
    let expected = format!("error: {} is not a directory\n", root.display());
    assert_output(&output, "an absent root", "", &expected, 2);
}

#[test]
fn a_root_with_no_markdown_file_is_an_error() {
    let directory = TempDir::new().expect("a temporary directory can be made");
    let output = run(&[OsStr::new("--root"), directory.path().as_os_str()]);
    let expected = format!(
        "error: no Markdown files under {}\n",
        directory.path().display()
    );
    assert_output(&output, "an empty root", "", &expected, 2);
}

#[cfg(unix)]
#[test]
fn an_argument_that_is_not_utf8_does_not_panic() {
    // `OsStrExt` is Unix's extension trait that gives `OsStr::from_bytes`, an `OsStr` of any bytes.
    // <https://doc.rust-lang.org/std/os/unix/ffi/trait.OsStrExt.html>
    use std::os::unix::ffi::OsStrExt;

    let directory = TempDir::new().expect("a temporary directory can be made");
    std::fs::write(directory.path().join("a.md"), "x").expect("a.md can be written");
    // `f`, a byte that is not UTF-8, then `.md`.
    let file = OsStr::from_bytes(&[0x66, 0xFF, 0x2E, 0x6D, 0x64]);
    let output = run(&[OsStr::new("--root"), directory.path().as_os_str(), file]);
    // `Path::display` writes the byte that is not UTF-8 as U+FFFD.
    assert_check_error(&output, "error: can't read f\u{FFFD}.md: ");
}

#[cfg(target_os = "linux")]
#[test]
fn a_file_that_is_not_utf8_is_read() {
    use std::os::unix::ffi::OsStrExt;

    // Linux only: macOS's file system refuses a name that is not UTF-8. A file that exists is
    // the only way to see that the name is kept as given, since a name converted with
    // `to_string_lossy` would name a file that does not exist.
    let directory = TempDir::new().expect("a temporary directory can be made");
    let file = OsStr::from_bytes(&[0x66, 0xFF, 0x2E, 0x6D, 0x64]);
    std::fs::write(directory.path().join(file), "x").expect("the file can be written");
    let output = run(&[OsStr::new("--root"), directory.path().as_os_str(), file]);
    let expected = "files: 1, code links: 0, problems: 0, changed: 0\n";
    assert_output(&output, "f\\xFF.md", expected, "", 0);
}

#[test]
fn the_root_may_start_with_a_dash() {
    // The argument after `--root` is its value whatever it starts with, so the root is `-x`:
    // an error of the check, with no usage line, not a usage error. It runs in an empty
    // directory, so that no `-x` is there.
    let directory = TempDir::new().expect("a temporary directory can be made");
    let output = run_in(directory.path(), &["--root", "-x"]);
    assert_output(
        &output,
        "--root -x",
        "",
        "error: -x is not a directory\n",
        2,
    );
}

#[test]
fn without_a_root_the_files_are_under_the_current_directory() {
    let output = run_in(Path::new(GOLDEN), &["valid/range.case"]);
    let expected = golden_text("valid/range.expected");
    assert_output(&output, "valid/range.case, run in GOLDEN", &expected, "", 0);
}

#[cfg(unix)]
#[test]
fn an_option_that_is_not_utf8_is_unknown() {
    use std::os::unix::ffi::OsStrExt;

    // `-`, then a byte that is not UTF-8, which `to_string_lossy` writes as U+FFFD.
    let option = OsStr::from_bytes(&[0x2D, 0xFF]);
    let output = run(&[option]);
    let expected = format!("error: unknown option -\u{FFFD}\n{USAGE}");
    assert_output(&output, "-\\xFF", "", &expected, 2);
}

/// A new temporary directory holding `code.txt`, with the text of `tests/golden/code/moved.txt`,
/// and `page.md`, whose one code link names its lines 2 to 4 and has no record; with
/// `doclinks.toml` of the text `settings` when that is given.
fn unrecorded_tree(settings: Option<&str>) -> TempDir {
    let directory = TempDir::new().expect("a temporary directory can be made");
    std::fs::write(
        directory.path().join("code.txt"),
        golden_text("code/moved.txt"),
    )
    .expect("code.txt can be written");
    std::fs::write(
        directory.path().join("page.md"),
        "[`waits`](code.txt#L2-L4)",
    )
    .expect("page.md can be written");
    if let Some(settings) = settings {
        std::fs::write(directory.path().join("doclinks.toml"), settings)
            .expect("doclinks.toml can be written");
    }
    directory
}

#[test]
fn a_changed_link_exits_zero() {
    let output = run(&["--root", GOLDEN, "records/changed.case"]);
    let expected = golden_text("records/changed.expected");
    assert_output(&output, "records/changed.case", &expected, "", 0);
}

#[test]
fn recorded_lines_elsewhere_exit_one() {
    // docs/spec.md, "The problems", row 12: a problem, so the status is 1 without `--strict`.
    let output = run(&["--root", GOLDEN, "records/elsewhere.case"]);
    let expected = golden_text("records/elsewhere.expected");
    assert_output(&output, "records/elsewhere.case", &expected, "", 1);
}

#[test]
fn strict_makes_a_changed_link_exit_one() {
    let expected = golden_text("records/changed.expected");
    let cases: [&[&str]; 2] = [
        &["--strict", "--root", GOLDEN, "records/changed.case"],
        &["--root", GOLDEN, "records/changed.case", "--strict"],
    ];
    for args in cases {
        let output = run(args);
        assert_output(&output, &format!("{args:?}"), &expected, "", 1);
    }
}

#[test]
fn strict_with_nothing_changed_exits_zero() {
    let output = run(&["--strict", "--root", GOLDEN, "records/recorded.case"]);
    let expected = golden_text("records/recorded.expected");
    assert_output(&output, "--strict records/recorded.case", &expected, "", 0);
}

#[test]
fn strict_with_a_problem_exits_one() {
    // The report has problems and no changed link, so `--strict` must still look at the problems.
    let output = run(&["--strict", "--root", GOLDEN, "errors/positions.case"]);
    let expected = golden_text("errors/positions.expected");
    assert_output(&output, "--strict errors/positions.case", &expected, "", 1);
}

#[test]
fn the_settings_are_read_from_the_root() {
    let tree = unrecorded_tree(Some("records = \"optional\"\n"));
    let output = run(&[OsStr::new("--root"), tree.path().as_os_str()]);
    let expected = "files: 1, code links: 1, problems: 0, changed: 0\n";
    assert_output(&output, "records optional", expected, "", 0);
}

#[test]
fn without_settings_a_record_is_required() {
    let tree = unrecorded_tree(None);
    let output = run(&[OsStr::new("--root"), tree.path().as_os_str()]);
    let expected = "page.md:1:1: link to code.txt#L2-L4: the link has no record\n\
                    files: 1, code links: 1, problems: 1, changed: 0\n";
    assert_output(&output, "no settings", expected, "", 1);
}

#[test]
fn bad_settings_are_an_error() {
    // The tree has a page to check, so that the error can only be the settings'.
    let tree = unrecorded_tree(Some("name = \"none\"\n"));
    let output = run(&[OsStr::new("--root"), tree.path().as_os_str()]);
    assert_check_error(&output, "error: can't read the settings ");
}

#[test]
fn options_may_repeat() {
    let output = run(&[
        "--strict",
        "--strict",
        "--root",
        GOLDEN,
        "records/recorded.case",
    ]);
    let expected = golden_text("records/recorded.expected");
    assert_output(&output, "--strict twice", &expected, "", 0);
}

/// A new temporary directory holding `code.txt`, with the text of `tests/golden/code/moved.txt`,
/// and each page of `pages`, a name and its text. A test's `doclinks.toml` is written the same way.
fn pages_tree(pages: &[(&str, &str)]) -> TempDir {
    let directory = TempDir::new().expect("a temporary directory can be made");
    std::fs::write(
        directory.path().join("code.txt"),
        golden_text("code/moved.txt"),
    )
    .expect("code.txt can be written");
    for (name, text) in pages {
        std::fs::write(directory.path().join(name), text).expect("a page can be written");
    }
    directory
}

/// The text of the file `name` under `directory`.
fn text_of(directory: &TempDir, name: &str) -> String {
    std::fs::read_to_string(directory.path().join(name)).expect("the file can be read")
}

/// A page whose link's recorded lines moved down one line, whole (`tests/rewrite.rs`, row 1).
const MOVED_PAGE: &str = "[`waits`](code.txt#L1-L3 \"335f556c c273420e\")\n";

/// `MOVED_PAGE` once fixed.
const FIXED_PAGE: &str = "[`waits`](code.txt#L2-L4 \"335f556c c273420e\")\n";

/// A page of three links with no record, on lines 1 to 3 (`tests/rewrite.rs`, row 28).
const THREE_LINES: &str = "[`waits`](code.txt#L2-L4)\n\
                           [`waits`](code.txt#L2-L4)\n\
                           [`waits`](code.txt#L2-L4)\n";

/// The problem of `THREE_LINES`' link on `line`, with its `\n`.
fn no_record_on(line: usize) -> String {
    format!("page.md:{line}:1: link to code.txt#L2-L4: the link has no record\n")
}

/// The line listed for `THREE_LINES`' link on `line` once recorded, with its `\n`.
fn recorded_on(line: usize) -> String {
    format!("page.md:{line}:1: link to code.txt#L2-L4: recorded \"335f556c c273420e\"\n")
}

#[test]
fn fix_lists_and_then_reports() {
    // `other.md` is not named, so it is neither fixed nor checked.
    let tree = pages_tree(&[("page.md", MOVED_PAGE), ("other.md", MOVED_PAGE)]);
    let output = run(&[
        OsStr::new("--fix"),
        OsStr::new("--root"),
        tree.path().as_os_str(),
        OsStr::new("page.md"),
    ]);
    let expected = "page.md:1:1: link to code.txt#L1-L3: moved to #L2-L4\n\
                    files: 1, code links: 1, problems: 0, changed: 0\n";
    assert_output(&output, "--fix page.md", expected, "", 0);
    assert_eq!(text_of(&tree, "page.md"), FIXED_PAGE, "page.md");
    assert_eq!(text_of(&tree, "other.md"), MOVED_PAGE, "other.md");
}

#[test]
fn fix_without_files_walks_the_root() {
    let tree = pages_tree(&[("a.md", FIXED_PAGE), ("b.md", MOVED_PAGE)]);
    let output = run_in(tree.path(), &["--fix"]);
    let expected = "b.md:1:1: link to code.txt#L1-L3: moved to #L2-L4\n\
                    files: 2, code links: 2, problems: 0, changed: 0\n";
    assert_output(&output, "--fix alone", expected, "", 0);
    assert_eq!(text_of(&tree, "a.md"), FIXED_PAGE, "a.md");
    assert_eq!(text_of(&tree, "b.md"), FIXED_PAGE, "b.md");
}

#[test]
fn strict_after_a_fix_sees_what_is_left() {
    // `tests/rewrite.rs`, row 6: the move is changed, so the check after it finds the link
    // changed, which `--strict` makes exit 1.
    let tree = pages_tree(&[(
        "page.md",
        "[`waits`](code.txt#L1-L3 \"335f556c 860bc816\")\n",
    )]);
    let output = run(&[
        OsStr::new("--fix"),
        OsStr::new("--strict"),
        OsStr::new("--root"),
        tree.path().as_os_str(),
        OsStr::new("page.md"),
    ]);
    let expected = "page.md:1:1: link to code.txt#L1-L3: moved to #L2-L4, changed\n\
                    page.md:1:1: link to code.txt#L2-L4: lines 2-4 have changed since they were recorded\n\
                    files: 1, code links: 1, problems: 0, changed: 1\n";
    assert_output(&output, "--fix --strict", expected, "", 1);
}

#[test]
fn record_lists_and_then_reports() {
    let tree = pages_tree(&[("page.md", "[`waits`](code.txt#L2-L4)\n")]);
    let output = run(&[
        OsStr::new("--record"),
        OsStr::new("--root"),
        tree.path().as_os_str(),
        OsStr::new("page.md"),
    ]);
    let expected = format!(
        "{}files: 1, code links: 1, problems: 0, changed: 0\n",
        recorded_on(1)
    );
    assert_output(&output, "--record page.md", &expected, "", 0);
    assert_eq!(
        text_of(&tree, "page.md"),
        "[`waits`](code.txt#L2-L4 \"335f556c c273420e\")\n"
    );
}

#[test]
fn record_takes_a_line() {
    let tree = pages_tree(&[("page.md", THREE_LINES)]);
    let output = run(&[
        OsStr::new("--record"),
        OsStr::new("--root"),
        tree.path().as_os_str(),
        OsStr::new("page.md:2"),
    ]);
    let expected = format!(
        "{}{}{}files: 1, code links: 3, problems: 2, changed: 0\n",
        recorded_on(2),
        no_record_on(1),
        no_record_on(3)
    );
    assert_output(&output, "--record page.md:2", &expected, "", 1);
}

#[test]
fn record_checks_each_page_once() {
    // `--record` after a file argument still splits it, and the page of two targets is checked
    // once.
    let tree = pages_tree(&[("page.md", THREE_LINES)]);
    let output = run(&[
        OsStr::new("page.md:1"),
        OsStr::new("--record"),
        OsStr::new("page.md:3"),
        OsStr::new("--root"),
        tree.path().as_os_str(),
    ]);
    let expected = format!(
        "{}{}{}files: 1, code links: 3, problems: 1, changed: 0\n",
        recorded_on(1),
        recorded_on(3),
        no_record_on(2)
    );
    assert_output(&output, "page.md:1 and page.md:3", &expected, "", 1);
}

#[test]
fn record_checks_the_pages_in_the_order_first_named() {
    // docs/spec.md, "Running it": after `--record` the pages are checked each once, in the order
    // they were first named, which here is neither the sorted order nor that of the last naming.
    let tree = pages_tree(&[("a.md", THREE_LINES), ("b.md", THREE_LINES)]);
    let output = run(&[
        OsStr::new("--record"),
        OsStr::new("--root"),
        tree.path().as_os_str(),
        OsStr::new("b.md:1"),
        OsStr::new("a.md:2"),
        OsStr::new("b.md:3"),
    ]);
    let expected = [
        recorded_on(1).replace("page.md", "b.md"),
        recorded_on(2).replace("page.md", "a.md"),
        recorded_on(3).replace("page.md", "b.md"),
        no_record_on(2).replace("page.md", "b.md"),
        no_record_on(1).replace("page.md", "a.md"),
        no_record_on(3).replace("page.md", "a.md"),
        "files: 2, code links: 6, problems: 3, changed: 0\n".to_owned(),
    ]
    .concat();
    assert_output(&output, "b.md:1 a.md:2 b.md:3", &expected, "", 1);
}

#[test]
fn record_reads_the_settings() {
    // Record is run under the settings of the root: with the name rule off, a link whose text is
    // not a code span is recorded, and the check that follows has no problem. Under the defaults
    // record would leave it, and the check would report that it has no record.
    let tree = pages_tree(&[
        ("doclinks.toml", "name = \"off\"\n"),
        ("page.md", "[see](code.txt#L2-L4)\n"),
    ]);
    let output = run(&[
        OsStr::new("--record"),
        OsStr::new("--root"),
        tree.path().as_os_str(),
        OsStr::new("page.md"),
    ]);
    let expected = format!(
        "{}files: 1, code links: 1, problems: 0, changed: 0\n",
        recorded_on(1)
    );
    assert_output(&output, "--record with name = \"off\"", &expected, "", 0);
    assert_eq!(
        text_of(&tree, "page.md"),
        "[see](code.txt#L2-L4 \"335f556c c273420e\")\n"
    );
}

#[test]
fn bad_settings_stop_a_fix() {
    // docs/spec.md, "Running it": the settings are read before the operation runs. Fix reads no
    // setting, but a settings file that can't be used still stops it, and the page is as it was.
    let tree = pages_tree(&[
        ("doclinks.toml", "name = \"none\"\n"),
        ("page.md", MOVED_PAGE),
    ]);
    let output = run(&[
        OsStr::new("--fix"),
        OsStr::new("--root"),
        tree.path().as_os_str(),
        OsStr::new("page.md"),
    ]);
    assert_check_error(&output, "error: can't read the settings ");
    assert_eq!(text_of(&tree, "page.md"), MOVED_PAGE);
}

#[cfg(unix)]
#[test]
fn record_splits_an_argument_that_is_not_utf8() {
    use std::os::unix::ffi::OsStrExt;

    // `f`, a byte that is not UTF-8, then `.md:2`: the line is split off, and the page, which is
    // not there, is named as given.
    let tree = pages_tree(&[("page.md", THREE_LINES)]);
    let file = OsStr::from_bytes(&[0x66, 0xFF, 0x2E, 0x6D, 0x64, 0x3A, 0x32]);
    let output = run(&[
        OsStr::new("--record"),
        OsStr::new("--root"),
        tree.path().as_os_str(),
        file,
    ]);
    // `Path::display` writes the byte that is not UTF-8 as U+FFFD.
    assert_check_error(&output, "error: can't read f\u{FFFD}.md: ");
}

#[test]
fn a_line_with_no_link_is_an_error() {
    let tree = pages_tree(&[("page.md", THREE_LINES)]);
    let output = run(&[
        OsStr::new("--record"),
        OsStr::new("--root"),
        tree.path().as_os_str(),
        OsStr::new("page.md:9"),
    ]);
    let expected = "error: page.md has no code link on line 9\n";
    assert_output(&output, "--record page.md:9", "", expected, 2);
    assert_eq!(text_of(&tree, "page.md"), THREE_LINES);
}

#[test]
fn without_record_a_line_is_part_of_the_name() {
    let tree = pages_tree(&[("page.md", THREE_LINES)]);
    let output = run(&[
        OsStr::new("--root"),
        tree.path().as_os_str(),
        OsStr::new("page.md:2"),
    ]);
    assert_check_error(&output, "error: can't read page.md:2: ");
}

#[test]
fn fix_and_record_may_repeat() {
    // docs/spec.md, "Running it": each option may be given more than once, to no further effect.
    let tree = pages_tree(&[("page.md", MOVED_PAGE)]);
    let output = run(&[
        OsStr::new("--fix"),
        OsStr::new("--fix"),
        OsStr::new("--root"),
        tree.path().as_os_str(),
        OsStr::new("page.md"),
    ]);
    let expected = "page.md:1:1: link to code.txt#L1-L3: moved to #L2-L4\n\
                    files: 1, code links: 1, problems: 0, changed: 0\n";
    assert_output(&output, "--fix twice", expected, "", 0);
    assert_eq!(text_of(&tree, "page.md"), FIXED_PAGE, "page.md after --fix");

    let tree = pages_tree(&[("page.md", "[`waits`](code.txt#L2-L4)\n")]);
    let output = run(&[
        OsStr::new("--record"),
        OsStr::new("--record"),
        OsStr::new("--root"),
        tree.path().as_os_str(),
        OsStr::new("page.md"),
    ]);
    let expected = format!(
        "{}files: 1, code links: 1, problems: 0, changed: 0\n",
        recorded_on(1)
    );
    assert_output(&output, "--record twice", &expected, "", 0);
}

#[test]
fn record_splits_only_a_line_number() {
    // docs/spec.md, "Running it": a line number is one to nine ASCII digits, the first not `0`.
    // Any other end is part of the file's name, which is not there. `\u{662}` is the
    // Arabic-Indic digit two, a digit that is not ASCII.
    let tree = pages_tree(&[("page.md", THREE_LINES)]);
    for rest in ["0", "01", "+2", "2a", "1234567890", "", "\u{662}"] {
        let argument = format!("page.md:{rest}");
        let output = run(&[
            OsStr::new("--record"),
            OsStr::new("--root"),
            tree.path().as_os_str(),
            OsStr::new(&argument),
        ]);
        assert_check_error(&output, &format!("error: can't read {argument}: "));
    }
    // Nine digits are a line number.
    let output = run(&[
        OsStr::new("--record"),
        OsStr::new("--root"),
        tree.path().as_os_str(),
        OsStr::new("page.md:123456789"),
    ]);
    let expected = "error: page.md has no code link on line 123456789\n";
    assert_output(&output, "page.md:123456789", "", expected, 2);
    // The split is at the last `:`, so the page here is `page.md:2`, which is not there.
    let output = run(&[
        OsStr::new("--record"),
        OsStr::new("--root"),
        tree.path().as_os_str(),
        OsStr::new("page.md:2:3"),
    ]);
    assert_check_error(&output, "error: can't read page.md:2: ");
    assert_eq!(text_of(&tree, "page.md"), THREE_LINES);
}
