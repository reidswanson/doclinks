//! The check's golden files: each case under `tests/golden/` is a Markdown text beside the
//! report expected of it, and each case is a test of its own (docs/dev/testing.md).
//!
//! A case is `…/<case>.case`, checked alone through `check_files` with the root `tests/golden`,
//! beside `<case>.expected`, which holds the report's text. The cases link to the files of
//! `tests/golden/code/`. A case's extension is not `md`, so that rumdl and the check run on the
//! repository pass it by. A new case is a new pair of files; no Rust changes. The `tryfn` crate
//! walks the directory and compares the texts.
//!
//! A case is checked under the settings of its top directory: `valid/` and `errors/` without
//! requiring records, `records/` with the defaults, and `unnamed/` with the name rule off
//! (docs/dev/testing.md). A case under any other directory panics, naming it.

use std::path::{Path, PathBuf};

use doclinks::{NameRule, Options, Records, check_files};

/// The root of the golden cases, and of the paths their links name.
const GOLDEN_ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/golden");

// With `harness = false` in Cargo.toml, this target is a plain program and `main` runs the
// tests: tryfn makes a test of each `.case` file, runs them, and ends the process with the run's
// exit status.
// https://doc.rust-lang.org/cargo/reference/cargo-targets.html#the-harness-field
fn main() {
    // `select` takes gitignore patterns, so `*.case` matches at any depth.
    tryfn::Harness::new(GOLDEN_ROOT, setup, test)
        .select(["*.case"])
        .test();
}

/// The path of `input` relative to [`GOLDEN_ROOT`], as in `errors/positions.case`.
///
/// # Panics
///
/// If `input` is not under [`GOLDEN_ROOT`], which the walk never gives.
fn below_root(input: &Path) -> &Path {
    input
        .strip_prefix(GOLDEN_ROOT)
        .expect("the walk gives only paths under the golden root")
}

/// The case's name: the parts of `input` below [`GOLDEN_ROOT`], joined with `/` whatever the
/// platform's separator, as in `errors/positions.case`.
fn case_name(input: &Path) -> String {
    below_root(input)
        .components()
        .map(|part| part.as_os_str().to_string_lossy())
        .collect::<Vec<_>>()
        .join("/")
}

/// The test case of `input`: its name, the input, and the expected file beside it.
fn setup(input: PathBuf) -> tryfn::Case {
    let expected_path = input.with_extension("expected");
    // `raw` turns off snapbox's filters, which read `[..]` and a line `...` as wildcards and
    // rewrite each `\` as `/`; only line ends are still normalized.
    let expected = tryfn::Data::read_from(&expected_path, Some(tryfn::DataFormat::Text)).raw();
    tryfn::Case {
        name: case_name(&input),
        fixture: input,
        expected,
    }
}

/// The settings the cases under `file`'s top directory are checked under.
///
/// # Panics
///
/// If that directory is not one of `valid`, `errors`, `records` and `unnamed`.
fn options_of(file: &Path) -> Options {
    let top = file
        .components()
        .next()
        .map(|part| part.as_os_str().to_string_lossy());
    match top.as_deref() {
        Some("valid" | "errors") => Options {
            name: NameRule::FirstLine,
            records: Records::Optional,
        },
        Some("records") => Options {
            name: NameRule::FirstLine,
            records: Records::Required,
        },
        Some("unnamed") => Options {
            name: NameRule::Off,
            records: Records::Required,
        },
        _ => panic!("{} is under no directory of settings", file.display()),
    }
}

/// What `input` gives: the text of the report of `check_files` on the one file `input`, relative
/// to [`GOLDEN_ROOT`], under the settings of its top directory.
///
/// # Errors
///
/// The text of the check's error, if it gives one.
fn test(input: &Path) -> Result<String, String> {
    let file = below_root(input).to_path_buf();
    let options = options_of(&file);
    match check_files(Path::new(GOLDEN_ROOT), &[file], &options) {
        Ok(report) => Ok(report.to_string()),
        Err(error) => Err(error.to_string()),
    }
}
