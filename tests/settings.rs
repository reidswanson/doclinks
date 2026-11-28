//! The settings file, `doclinks.toml` at a root: its keys, its defaults and its errors
//! (docs/spec.md, "The settings").
//!
//! Each case is a temporary directory, the root, holding the file or not, and what
//! `Options::load` of it gives. The texts of the TOML parser's errors are not compared: an error's
//! text is checked to be the crate's own words, the path and then the error's message, on one
//! line.

use std::path::Path;

use doclinks::{Error, NameRule, Options, Records};
use tempfile::TempDir;

/// What a case's root holds at `doclinks.toml`.
enum File {
    /// Nothing.
    Absent,
    /// A file of this text.
    Text(&'static str),
    /// A file of these bytes.
    Bytes(&'static [u8]),
    /// A directory.
    Directory,
}

/// What `Options::load` must give.
enum Expected {
    /// These settings.
    Settings(Options),
    /// `Error::Settings`, with this message when it is given.
    Error(Option<&'static str>),
}

/// The defaults, written out so that the cases check them too (docs/spec.md, "The settings").
const DEFAULTS: Options = Options {
    name: NameRule::FirstLine,
    records: Records::Required,
};

/// A new temporary directory, the root, with `file` at its `doclinks.toml`.
fn root_with(file: &File) -> TempDir {
    let root = TempDir::new().expect("a temporary directory can be made");
    let path = root.path().join("doclinks.toml");
    match file {
        File::Absent => {}
        File::Text(text) => std::fs::write(&path, text).expect("the settings can be written"),
        File::Bytes(bytes) => std::fs::write(&path, bytes).expect("the settings can be written"),
        File::Directory => std::fs::create_dir(&path).expect("the directory can be made"),
    }
    root
}

/// Checks that `result`, of loading the settings of `root`, is `Error::Settings` with the path
/// of `root`'s settings file and a text of one line, the crate's own words and then the error's
/// message, and with `message` when it is given. `case` names the case in a failure's message.
fn assert_settings_error(
    result: Result<Options, Error>,
    root: &Path,
    message: Option<&str>,
    case: &str,
) {
    let expected_path = root.join("doclinks.toml");
    let error = match result {
        Err(error) => error,
        Ok(options) => panic!("{case}: gave {options:?}, not an error"),
    };
    let text = error.to_string();
    let Error::Settings {
        path,
        message: actual_message,
    } = error
    else {
        panic!("{case}: gave {error:?}, not Error::Settings");
    };
    assert_eq!(path, expected_path, "{case}: the error's path");
    let prefix = format!("can't read the settings {}: ", expected_path.display());
    assert!(
        text.starts_with(&prefix),
        "{case}: {text:?} starts with {prefix:?}"
    );
    assert!(!text.contains('\n'), "{case}: {text:?} is one line");
    assert!(
        !actual_message.is_empty(),
        "{case}: the error says why, in {text:?}"
    );
    assert_eq!(
        text,
        format!("{prefix}{actual_message}"),
        "{case}: the error's text"
    );
    if let Some(message) = message {
        assert_eq!(actual_message, message, "{case}: the error's message");
    }
}

#[test]
fn the_settings_file_is_read() {
    let cases: [(&str, File, Expected); 13] = [
        ("no file", File::Absent, Expected::Settings(DEFAULTS)),
        (
            "an empty file",
            File::Text(""),
            Expected::Settings(DEFAULTS),
        ),
        (
            "the name rule off",
            File::Text("name = \"off\"\n"),
            Expected::Settings(Options {
                name: NameRule::Off,
                records: Records::Required,
            }),
        ),
        (
            "records optional",
            File::Text("records = \"optional\"\n"),
            Expected::Settings(Options {
                name: NameRule::FirstLine,
                records: Records::Optional,
            }),
        ),
        (
            "the defaults written out",
            File::Text("name = \"first-line\"\nrecords = \"required\"\n"),
            Expected::Settings(DEFAULTS),
        ),
        (
            "both keys and a comment",
            File::Text(
                "# Links into function bodies, not yet recorded.\nname = \"off\"\nrecords = \"optional\"\n",
            ),
            Expected::Settings(Options {
                name: NameRule::Off,
                records: Records::Optional,
            }),
        ),
        (
            "a value the name rule does not have",
            File::Text("name = \"none\"\n"),
            Expected::Error(None),
        ),
        (
            "a value that is not a string",
            File::Text("name = 1\n"),
            Expected::Error(None),
        ),
        (
            "a key the settings do not have",
            File::Text("rule = \"off\"\n"),
            Expected::Error(None),
        ),
        (
            "a key under a table",
            File::Text("[check]\nname = \"off\"\n"),
            Expected::Error(None),
        ),
        (
            "text that is not TOML",
            File::Text("name =\n"),
            Expected::Error(None),
        ),
        (
            "bytes that are not UTF-8",
            File::Bytes(&[0xFF, 0xFE]),
            Expected::Error(Some("the file is not UTF-8 text")),
        ),
        ("a directory", File::Directory, Expected::Error(None)),
    ];
    for (case, file, expected) in cases {
        let root = root_with(&file);
        let result = Options::load(root.path());
        match expected {
            Expected::Settings(options) => {
                let actual = result.unwrap_or_else(|error| panic!("{case}: gave {error:?}"));
                assert_eq!(actual, options, "{case}");
            }
            Expected::Error(message) => {
                assert_settings_error(result, root.path(), message, case);
            }
        }
    }
}

#[test]
fn a_root_that_is_a_regular_file_has_the_defaults() {
    // Reading `doclinks.toml` under a regular file fails with `NotADirectory`, or with `NotFound`
    // on a platform that gives that, and either is no file (docs/spec.md, "The settings"). The
    // file's text is a settings file's, so that reading the root itself would give otherwise.
    let directory = TempDir::new().expect("a temporary directory can be made");
    let root = directory.path().join("root");
    std::fs::write(&root, "name = \"off\"\n").expect("the root can be written");
    let options = Options::load(&root).unwrap_or_else(|error| panic!("gave {error:?}"));
    assert_eq!(options, DEFAULTS);
}
