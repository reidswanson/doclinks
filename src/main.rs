//! `doclinks`: checks that links from Markdown pages to lines of code still point at the
//! lines they were written for (docs/spec.md, "Running it").
//!
//! `doclinks [--root <dir>] [--strict] [--fix | --record] [<file>...]` reads the settings of the
//! root, its `doclinks.toml` (docs/spec.md, "The settings"), and then checks each `<file>`, a path
//! relative to the root, or every Markdown file under the root when none is given. The root is `.`
//! without `--root`. It prints the report and exits 0 when it has no problem and 1 when it has
//! any; under `--strict` a changed link exits 1 too. A usage error, a settings file that can't be
//! used, or an error of the check or of a rewrite exits 2.
//!
//! `--version` or `-V` prints `doclinks` and the package's version, and `--help` or `-h` the
//! usage line, each to standard output with exit status 0, whatever else is given; with both, it
//! prints the usage line.
//!
//! Before the check, `--fix` puts each link of the files, or of every Markdown file under the
//! root, whose recorded lines moved back on them, and `--record` gives each link of the files,
//! of which there must be one at least, its record now (docs/spec.md, "Fixing and recording").
//! Each lists a line for each link it acted on. Under `--record`, a file argument that ends with
//! `:` and a line number, as `docs/a.md:40`, records only the links that start on that line of
//! the page, and the pages are then checked each once.

use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use doclinks::{Options, RecordTarget, check_files, check_tree, fix_files, fix_tree, record_files};

/// The usage line, without its `\n`.
const USAGE: &str = "usage: doclinks [--root <dir>] [--strict] [--fix | --record] [<file>...]";

/// The version line, without its `\n`: the command's name and its package's version.
const VERSION: &str = concat!("doclinks ", env!("CARGO_PKG_VERSION"));

/// What the arguments ask for.
enum Request {
    /// `--help` or `-h`, given anywhere: print the usage line.
    Help,
    /// `--version` or `-V`, given anywhere, and no help asked for: print the version line.
    Version,
    /// Check `files` under `root`, or every Markdown file under it when `files` is empty.
    Check {
        /// The value of `--root`, or `.` without it.
        root: PathBuf,
        /// The files to check, as they were given; after `--record`, the targets' pages, each
        /// once, in the order they were first named.
        files: Vec<PathBuf>,
        /// Whether `--strict` was given: a changed link then exits 1.
        strict: bool,
        /// `--fix` or `--record`, run before the check, or `None` for the check alone.
        operation: Option<Operation>,
    },
}

/// An operation that rewrites pages before the check.
enum Operation {
    /// `--fix`: fix the links of the files, or of every Markdown file under the root.
    Fix,
    /// `--record`: record the links of these targets, one at least.
    Record(Vec<RecordTarget>),
}

fn main() -> ExitCode {
    // `args_os` rather than `args`, so that an argument that is not UTF-8 does not panic.
    let args: Vec<OsString> = std::env::args_os().skip(1).collect();
    match read_args(&args) {
        Ok(Request::Help) => print_usage(),
        Ok(Request::Version) => print_version(),
        Ok(Request::Check {
            root,
            files,
            strict,
            operation,
        }) => check(&root, &files, strict, operation),
        Err(problem) => print_usage_error(&problem),
    }
}

/// The request `args` make, the program's name left out, or the `{problem}` of the first usage
/// error.
fn read_args(args: &[OsString]) -> Result<Request, String> {
    // Help is looked for first, in every argument, so that `--root --help` is help too.
    // `as_os_str` gives `&OsStr`, which compares with a `&str` without converting the argument.
    if args
        .iter()
        .any(|arg| arg.as_os_str() == "--help" || arg.as_os_str() == "-h")
    {
        return Ok(Request::Help);
    }
    // The version is looked for next, in every argument too, so that it holds whatever else is
    // given, a usage error included, but loses to help.
    if args
        .iter()
        .any(|arg| arg.as_os_str() == "--version" || arg.as_os_str() == "-V")
    {
        return Ok(Request::Version);
    }
    let mut root = None;
    let mut files = Vec::new();
    let mut strict = false;
    let mut fix = false;
    let mut record = false;
    // An iterator rather than a `for` loop, so that `--root` can take the argument after it.
    let mut rest = args.iter();
    while let Some(arg) = rest.next() {
        if arg.as_os_str() == "--root" {
            // Found on reading the option, before its value is looked for.
            if root.is_some() {
                return Err("--root is given twice".to_owned());
            }
            // The next argument is the value whatever it starts with. `ok_or` turns a missing
            // one into `Err` of the `&str`, and `?` returns it, converted to the `String` of
            // the function's error type through `From`.
            let value = rest.next().ok_or("--root needs a directory")?;
            root = Some(PathBuf::from(value));
        } else if arg.as_os_str() == "--strict" {
            // Matched whole, so `--strictly` is an unknown option; given again, it is the same.
            strict = true;
        } else if arg.as_os_str() == "--fix" {
            // Found on reading the second of the two; either given again is the same.
            if record {
                return Err(BOTH_OPERATIONS.to_owned());
            }
            fix = true;
        } else if arg.as_os_str() == "--record" {
            if fix {
                return Err(BOTH_OPERATIONS.to_owned());
            }
            record = true;
        } else if arg.as_encoded_bytes().starts_with(b"-") {
            return Err(format!("unknown option {}", arg.to_string_lossy()));
        } else {
            files.push(PathBuf::from(arg));
        }
    }
    let operation = if record {
        // Found after every argument is read, so only when no other usage error is.
        if files.is_empty() {
            return Err("--record needs a file".to_owned());
        }
        // The arguments are split once all are read, so `--record` may come after them.
        let targets: Vec<RecordTarget> = files.iter().map(|file| record_target(file)).collect();
        files = pages_of(&targets);
        Some(Operation::Record(targets))
    } else if fix {
        Some(Operation::Fix)
    } else {
        None
    };
    Ok(Request::Check {
        root: root.unwrap_or_else(|| PathBuf::from(".")),
        files,
        strict,
        operation,
    })
}

/// The `{problem}` of `--fix` and `--record` given together.
const BOTH_OPERATIONS: &str = "--fix and --record can't be given together";

/// The target that a file argument of `--record` names: its page and line when it ends with `:`
/// and a line number, and the whole argument with no line otherwise (docs/spec.md, "Running it").
fn record_target(file: &Path) -> RecordTarget {
    match split_line(file.as_os_str()) {
        Some((page, line)) => RecordTarget {
            file: PathBuf::from(page),
            line: Some(line),
        },
        None => RecordTarget {
            file: file.to_path_buf(),
            line: None,
        },
    }
}

/// What stands before the last `:` of `argument`, and the line number after it, when what is
/// after it is one.
///
/// On Unix the argument is split as bytes, so that one that is not UTF-8 is split too: `:` and
/// the ASCII digits are single bytes, and never part of another character's.
#[cfg(unix)]
fn split_line(argument: &OsStr) -> Option<(&OsStr, usize)> {
    use std::os::unix::ffi::OsStrExt;

    let bytes = argument.as_bytes();
    let colon = bytes.iter().rposition(|&byte| byte == b':')?;
    let line = line_number(&bytes[colon + 1..])?;
    Some((OsStr::from_bytes(&bytes[..colon]), line))
}

/// What stands before the last `:` of `argument`, and the line number after it, when what is
/// after it is one.
///
/// Elsewhere only an argument that is Unicode text is split, since an `OsStr` is cut at a byte
/// only by `unsafe` code or an unstable API.
#[cfg(not(unix))]
fn split_line(argument: &OsStr) -> Option<(&OsStr, usize)> {
    let (page, digits) = argument.to_str()?.rsplit_once(':')?;
    Some((OsStr::new(page), line_number(digits.as_bytes())?))
}

/// The number `digits` writes when they are one to nine ASCII digits, the first not `0`, and
/// `None` otherwise: a `+`, a digit that is not ASCII, or a tenth digit is no line number.
fn line_number(digits: &[u8]) -> Option<usize> {
    let well_formed = (1..=9).contains(&digits.len())
        && !digits.starts_with(b"0")
        && digits.iter().all(u8::is_ascii_digit);
    if !well_formed {
        return None;
    }
    // ASCII digits are UTF-8, and nine of them fit in a `usize` on every platform.
    std::str::from_utf8(digits).ok()?.parse().ok()
}

/// The pages of `targets`, each once, in the order they were first named, two being the same
/// when their paths as given are equal (docs/spec.md, "Running it").
fn pages_of(targets: &[RecordTarget]) -> Vec<PathBuf> {
    let mut pages: Vec<PathBuf> = Vec::new();
    for target in targets {
        // `as_os_str`, since `Path`'s own `==` compares components, and takes `a/b` for `a//b`.
        if !pages
            .iter()
            .any(|page| page.as_os_str() == target.file.as_os_str())
        {
            pages.push(target.file.clone());
        }
    }
    pages
}

/// Prints the usage line to standard output: exit status 0.
fn print_usage() -> ExitCode {
    println!("{USAGE}");
    ExitCode::SUCCESS
}

/// Prints the version line to standard output: exit status 0.
fn print_version() -> ExitCode {
    println!("{VERSION}");
    ExitCode::SUCCESS
}

/// Prints `error: {problem}` and the usage line to standard error: exit status 2.
fn print_usage_error(problem: &str) -> ExitCode {
    eprintln!("error: {problem}");
    eprintln!("{USAGE}");
    ExitCode::from(2)
}

/// Loads the settings of `root`, then runs `operation` and prints a line for each link it acted
/// on, then checks `files` under it, or every Markdown file under it when `files` is empty, and
/// prints the report to standard output, or the library's error to standard error: exit status 0
/// with no problem and, under `strict`, no changed link; 1 otherwise; and 2 on an error, with what
/// was printed before it left as it is (docs/spec.md, "Running it").
fn check(root: &Path, files: &[PathBuf], strict: bool, operation: Option<Operation>) -> ExitCode {
    let options = match Options::load(root) {
        Ok(options) => options,
        Err(error) => {
            eprintln!("error: {error}");
            return ExitCode::from(2);
        }
    };
    let rewrites = match operation {
        None => Ok(Vec::new()),
        Some(Operation::Fix) if files.is_empty() => fix_tree(root),
        Some(Operation::Fix) => fix_files(root, files),
        Some(Operation::Record(targets)) => record_files(root, &targets, &options),
    };
    match rewrites {
        Ok(rewrites) => {
            for rewrite in &rewrites {
                println!("{rewrite}");
            }
        }
        Err(error) => {
            eprintln!("error: {error}");
            return ExitCode::from(2);
        }
    }
    let result = if files.is_empty() {
        check_tree(root, &options)
    } else {
        check_files(root, files, &options)
    };
    match result {
        Ok(report) => {
            // The report's text ends with its own `\n`. On a closed pipe `print!` panics, exit
            // status 101, as in most Rust commands: the report is short, and read whole.
            print!("{report}");
            // `from(1)` rather than `FAILURE`, whose value std leaves to the platform.
            let passed = report.problems.is_empty() && (!strict || report.changed.is_empty());
            if passed {
                ExitCode::SUCCESS
            } else {
                ExitCode::from(1)
            }
        }
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::from(2)
        }
    }
}
