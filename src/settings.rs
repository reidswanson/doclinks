//! The settings a check is made under, and their reading from a root's `doclinks.toml`
//! (docs/spec.md, "The settings").

use std::io::ErrorKind;
use std::path::Path;

use serde::Deserialize;

use crate::Error;

/// Whether a link's text must name an item on its first line.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum NameRule {
    /// The text is one code span, and the first line holds its name.
    #[default]
    FirstLine,
    /// The text is not looked at.
    Off,
}

/// Whether a link must have a record.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Records {
    /// A link with no record is a problem.
    #[default]
    Required,
    /// A link with no record is checked without one.
    Optional,
}

/// The settings of a check.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Options {
    /// The name rule.
    pub name: NameRule,
    /// Whether records are required.
    pub records: Records,
}

impl Options {
    /// The settings of `root`: those of `root/doclinks.toml`, or the defaults when there is no
    /// such file, reading it having failed with `NotFound` or `NotADirectory` (docs/spec.md, "The
    /// settings"). A key left out has its default.
    ///
    /// # Errors
    ///
    /// [`Error::Settings`] when the file is there and can't be used: it can't be read for another
    /// reason, it is not UTF-8 or not TOML, or it has a key or a value the settings do not have.
    pub fn load(root: &Path) -> Result<Self, Error> {
        let path = root.join("doclinks.toml");
        // `io::Error`'s text, the TOML error's `message()` and the UTF-8 text are each one line,
        // as `Error::Settings` is.
        let settings_error = |message: String| Error::Settings {
            path: path.clone(),
            message,
        };
        let bytes = match std::fs::read(&path) {
            Ok(bytes) => bytes,
            // `NotADirectory` is a root that is a regular file, or a path under one.
            Err(error)
                if matches!(error.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory) =>
            {
                return Ok(Self::default());
            }
            Err(error) => return Err(settings_error(error.to_string())),
        };
        let text = String::from_utf8(bytes)
            .map_err(|_| settings_error("the file is not UTF-8 text".to_owned()))?;
        // `message()`, not the error's `Display`, which is several lines with a drawing of the
        // line at fault.
        let file: SettingsFile =
            toml::from_str(&text).map_err(|error| settings_error(error.message().to_owned()))?;
        Ok(Self {
            name: file.name.map_or_else(NameRule::default, NameRule::from),
            records: file.records.map_or_else(Records::default, Records::from),
        })
    }
}

/// The settings file as TOML gives it: a key left out is `None`, and any other key is an error.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SettingsFile {
    /// The key `name`.
    name: Option<NameValue>,
    /// The key `records`.
    records: Option<RecordsValue>,
}

/// The values of `name`, as the file writes them.
#[derive(Deserialize)]
#[serde(rename_all = "kebab-case")]
enum NameValue {
    /// `"first-line"`.
    FirstLine,
    /// `"off"`.
    Off,
}

/// The values of `records`, as the file writes them.
#[derive(Deserialize)]
#[serde(rename_all = "kebab-case")]
enum RecordsValue {
    /// `"required"`.
    Required,
    /// `"optional"`.
    Optional,
}

impl From<NameValue> for NameRule {
    fn from(value: NameValue) -> Self {
        match value {
            NameValue::FirstLine => Self::FirstLine,
            NameValue::Off => Self::Off,
        }
    }
}

impl From<RecordsValue> for Records {
    fn from(value: RecordsValue) -> Self {
        match value {
            RecordsValue::Required => Self::Required,
            RecordsValue::Optional => Self::Optional,
        }
    }
}
