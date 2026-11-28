//! `doclinks`: checks that links from Markdown pages to lines of code still point at the
//! lines they were written for (docs/spec.md, "Running it").
//!
//! `doclinks [--root <dir>] [--strict] [<file>...]` reads the settings of the root, its
//! `doclinks.toml` (docs/spec.md, "The settings"), and then checks each `<file>`, a path relative
//! to the root, or every Markdown file under the root when none is given. The root is `.` without
//! `--root`. It prints the report and exits 0 when it has no problem and 1 when it has any; under
//! `--strict` a changed link exits 1 too. A usage error, a settings file that can't be used, or an
//! error of the check exits 2.

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use doclinks::{Options, check_files, check_tree};

/// The usage line, without its `\n`.
const USAGE: &str = "usage: doclinks [--root <dir>] [--strict] [<file>...]";

/// What the arguments ask for.
enum Request {
    /// `--help` or `-h`, given anywhere: print the usage line.
    Help,
    /// Check `files` under `root`, or every Markdown file under it when `files` is empty.
    Check {
        /// The value of `--root`, or `.` without it.
        root: PathBuf,
        /// The files, as they were given.
        files: Vec<PathBuf>,
        /// Whether `--strict` was given: a changed link then exits 1.
        strict: bool,
    },
}

fn main() -> ExitCode {
    // `args_os` rather than `args`, so that an argument that is not UTF-8 does not panic.
    let args: Vec<OsString> = std::env::args_os().skip(1).collect();
    match read_args(&args) {
        Ok(Request::Help) => print_usage(),
        Ok(Request::Check {
            root,
            files,
            strict,
        }) => check(&root, &files, strict),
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
    let mut root = None;
    let mut files = Vec::new();
    let mut strict = false;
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
        } else if arg.as_encoded_bytes().starts_with(b"-") {
            return Err(format!("unknown option {}", arg.to_string_lossy()));
        } else {
            files.push(PathBuf::from(arg));
        }
    }
    Ok(Request::Check {
        root: root.unwrap_or_else(|| PathBuf::from(".")),
        files,
        strict,
    })
}

/// Prints the usage line to standard output: exit status 0.
fn print_usage() -> ExitCode {
    println!("{USAGE}");
    ExitCode::SUCCESS
}

/// Prints `error: {problem}` and the usage line to standard error: exit status 2.
fn print_usage_error(problem: &str) -> ExitCode {
    eprintln!("error: {problem}");
    eprintln!("{USAGE}");
    ExitCode::from(2)
}

/// Loads the settings of `root`, then checks `files` under it, or every Markdown file under it
/// when `files` is empty, and prints the report to standard output, or the library's error to
/// standard error: exit status 0 with no problem and, under `strict`, no changed link; 1
/// otherwise; and 2 on an error.
fn check(root: &Path, files: &[PathBuf], strict: bool) -> ExitCode {
    let options = match Options::load(root) {
        Ok(options) => options,
        Err(error) => {
            eprintln!("error: {error}");
            return ExitCode::from(2);
        }
    };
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
