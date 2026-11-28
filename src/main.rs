//! `doclinks`: checks that links from Markdown pages to lines of code still point at the
//! lines they were written for (docs/spec.md, "Running it").
//!
//! `doclinks [--root <dir>] [<file>...]` checks each `<file>`, a path relative to the root,
//! or every Markdown file under the root when none is given. The root is `.` without `--root`.
//! It prints the report and exits 0 when it has no problem and 1 when it has any; a usage error
//! or an error of the check exits 2.

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use doclinks::{NameRule, Options, Records, check_files, check_tree};

/// The usage line, without its `\n`.
const USAGE: &str = "usage: doclinks [--root <dir>] [<file>...]";

/// The settings the command checks under, until it reads them from the root's `doclinks.toml`:
/// those of 0.1.0, which required no record. Piece 05 replaces this constant with
/// `Options::load`.
const OPTIONS: Options = Options {
    name: NameRule::FirstLine,
    records: Records::Optional,
};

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
    },
}

fn main() -> ExitCode {
    // `args_os` rather than `args`, so that an argument that is not UTF-8 does not panic.
    let args: Vec<OsString> = std::env::args_os().skip(1).collect();
    match read_args(&args) {
        Ok(Request::Help) => print_usage(),
        Ok(Request::Check { root, files }) => check(&root, &files),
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
        } else if arg.as_encoded_bytes().starts_with(b"-") {
            return Err(format!("unknown option {}", arg.to_string_lossy()));
        } else {
            files.push(PathBuf::from(arg));
        }
    }
    Ok(Request::Check {
        root: root.unwrap_or_else(|| PathBuf::from(".")),
        files,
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

/// Checks `files` under `root`, or every Markdown file under it when `files` is empty, and prints
/// the report to standard output, or the library's error to standard error: exit status 0 with no
/// problem, 1 with any, and 2 on an error.
fn check(root: &Path, files: &[PathBuf]) -> ExitCode {
    let result = if files.is_empty() {
        check_tree(root, &OPTIONS)
    } else {
        check_files(root, files, &OPTIONS)
    };
    match result {
        Ok(report) => {
            // The report's text ends with its own `\n`. On a closed pipe `print!` panics, exit
            // status 101, as in most Rust commands: the report is short, and read whole.
            print!("{report}");
            // `from(1)` rather than `FAILURE`, whose value std leaves to the platform.
            if report.problems.is_empty() {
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
