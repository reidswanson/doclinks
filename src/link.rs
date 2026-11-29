//! Markdown to code links, and the rules that read a link alone: its fragment, its name, whether
//! a line holds that name, the hint, and its position (docs/spec.md, "The form" and
//! "What is checked").

use pulldown_cmark::{Event, LinkType, Options, Parser, Tag, TagEnd};

use crate::ProblemKind;

/// A code link as found in a Markdown text.
pub(crate) struct CodeLink {
    /// The byte offset of the link's `[` in the text.
    pub(crate) offset: usize,
    /// The byte after the link's last, in the text.
    pub(crate) end: usize,
    /// The link's destination, as the parser gives it.
    pub(crate) destination: String,
    /// What is before the destination's first `#`.
    pub(crate) path: String,
    /// What is after the destination's first `#`.
    pub(crate) fragment: String,
    /// The code text, or `None` when the link's text is not one code span.
    pub(crate) code_text: Option<String>,
    /// The link's title, empty when it has none.
    pub(crate) title: String,
    /// Whether the link is an inline link, which alone can be rewritten.
    pub(crate) inline: bool,
}

/// The code links of `markdown`, in the order of their offsets.
pub(crate) fn code_links(markdown: &str) -> Vec<CodeLink> {
    // GitHub's tables and footnotes: the first unescapes `\|` in a cell, and the second reads a
    // footnote's indented paragraphs as text, not as a code block.
    let options = Options::ENABLE_TABLES | Options::ENABLE_FOOTNOTES;
    // The links whose `Start` has been seen and whose `End` has not, innermost last. CommonMark
    // allows no link inside a link, but a link's text may hold an autolink, which the parser gives
    // as a link of its own: `[a <https://b.c> d](x.rs#L1)` is two links, one inside the other.
    let mut open_links: Vec<OpenLink> = Vec::new();
    let mut code_links = Vec::new();
    // `into_offset_iter` gives each event with the byte range of the text it comes from.
    for (event, range) in Parser::new_ext(markdown, options).into_offset_iter() {
        if let Event::End(TagEnd::Link) = event {
            let closed = open_links
                .pop()
                .expect("the parser ends only a link it started");
            if let Some(code_link) = closed.into_code_link() {
                code_links.push(code_link);
            }
        }
        // Every event between a link's `Start` and its `End` is part of its text, the `Start` and
        // `End` of an autolink inside it included.
        for open_link in &mut open_links {
            open_link.add_to_text(&event);
        }
        if let Event::Start(Tag::Link {
            link_type,
            dest_url,
            title,
            ..
        }) = event
        {
            // Every link is opened, an email autolink too, so that its `End` closes it and not
            // the link around it.
            open_links.push(OpenLink {
                offset: range.start,
                end: range.end,
                destination: dest_url.into_string(),
                title: title.into_string(),
                link_type,
                text_events: 0,
                first_code: None,
            });
        }
    }
    // A link is pushed at its `End`, so an inner link would come before the one around it. Only
    // an autolink is ever inside a link, and it is never a code link, so today this changes
    // nothing; it keeps the order should the parser ever nest a code link.
    code_links.sort_by_key(|code_link| code_link.offset);
    code_links
}

/// A link whose `Start` event has been read and whose `End` has not.
struct OpenLink {
    /// The byte offset of the link's `[`.
    offset: usize,
    /// The byte after the link's last: the `Start` event's range covers the whole link.
    end: usize,
    /// The link's destination, as the parser gives it.
    destination: String,
    /// The link's title, as the parser gives it.
    title: String,
    /// The kind of link, as the parser gives it.
    link_type: LinkType,
    /// The number of events in the link's text so far.
    text_events: usize,
    /// The content of the text's first event, when that event is a code span.
    first_code: Option<String>,
}

impl OpenLink {
    /// Counts `event` as part of the link's text, and keeps its content when it is the text's first
    /// event and a code span.
    fn add_to_text(&mut self, event: &Event<'_>) {
        if let (0, Event::Code(code)) = (self.text_events, event) {
            self.first_code = Some(code.to_string());
        }
        self.text_events += 1;
    }

    /// The link as a code link, or `None` when it is not one (docs/spec.md, "The links
    /// left alone").
    fn into_code_link(self) -> Option<CodeLink> {
        // An email autolink, as `<ops#L1@example.com>`, is given with no `mailto:`, so the scheme
        // rule would not leave it alone.
        if self.link_type == LinkType::Email {
            return None;
        }
        // The parts borrow `destination`, which the link below takes, so they are copied first.
        let (path_part, fragment_part) = code_link_parts(&self.destination)?;
        let path = path_part.to_string();
        let fragment = fragment_part.to_string();
        // The text is a code span when it is exactly one event, and that event is one.
        let code_text = if self.text_events == 1 {
            self.first_code
        } else {
            None
        };
        Some(CodeLink {
            offset: self.offset,
            end: self.end,
            destination: self.destination,
            path,
            fragment,
            code_text,
            title: self.title,
            inline: self.link_type == LinkType::Inline,
        })
    }
}

/// The path and fragment of `destination` when it is a code link's: it names no scheme and no
/// host, has a `#`, a path that is not empty and does not end with `.md`, and a fragment that
/// starts with `L` or `l` and a digit.
#[expect(
    clippy::case_sensitive_file_extension_comparisons,
    reason = "only a lower-case `.md` is a page (docs/spec.md, \"The links left alone\")"
)]
fn code_link_parts(destination: &str) -> Option<(&str, &str)> {
    if starts_with_scheme(destination) || destination.starts_with("//") {
        return None;
    }
    let (path, fragment) = destination.split_once('#')?;
    if path.is_empty() || path.ends_with(".md") {
        return None;
    }
    let mut fragment_bytes = fragment.bytes();
    let starts_with_line = matches!(fragment_bytes.next(), Some(b'L' | b'l'))
        && fragment_bytes
            .next()
            .is_some_and(|byte| byte.is_ascii_digit());
    starts_with_line.then_some((path, fragment))
}

/// Whether `destination` starts with a scheme: an ASCII letter, then any of ASCII letters,
/// digits, `+`, `.` and `-`, then `:`.
fn starts_with_scheme(destination: &str) -> bool {
    let mut bytes = destination.bytes();
    if !bytes.next().is_some_and(|byte| byte.is_ascii_alphabetic()) {
        return false;
    }
    for byte in bytes {
        match byte {
            b':' => return true,
            b'+' | b'.' | b'-' => {}
            other if other.is_ascii_alphanumeric() => {}
            _ => return false,
        }
    }
    false
}

/// The lines a fragment names, both from 1 and `first <= last`.
pub(crate) struct LineRange {
    /// The first line named.
    pub(crate) first: usize,
    /// The last line named, `first` for a single line.
    pub(crate) last: usize,
}

impl LineRange {
    /// Whether the range covers one line, as `#L8` and `#L8-L8` both do.
    pub(crate) fn covers_one_line(&self) -> bool {
        self.first == self.last
    }
}

/// The lines `fragment` names: `Err(BadFragment)` or `Err(ReversedRange)` otherwise.
pub(crate) fn line_range(fragment: &str) -> Result<LineRange, ProblemKind> {
    let (first_text, last_text) = match fragment.split_once('-') {
        Some((before_dash, after_dash)) => (before_dash, Some(after_dash)),
        None => (fragment, None),
    };
    let first = line_number(first_text).ok_or(ProblemKind::BadFragment)?;
    let last = match last_text {
        Some(given_last) => line_number(given_last).ok_or(ProblemKind::BadFragment)?,
        None => first,
    };
    if last < first {
        return Err(ProblemKind::ReversedRange);
    }
    Ok(LineRange { first, last })
}

/// The number of `L<n>`, where `<n>` is one to nine ASCII digits, the first not `0`; `None` for
/// any other text.
fn line_number(text: &str) -> Option<usize> {
    let digits = text.strip_prefix('L')?;
    let well_formed = (1..=9).contains(&digits.len())
        && !digits.starts_with('0')
        && digits.bytes().all(|byte| byte.is_ascii_digit());
    // Nine digits are below `u32::MAX`, so the parse can't overflow on any platform.
    if well_formed {
        digits.parse().ok()
    } else {
        None
    }
}

/// The name a code text asks for: without one trailing `()`, and then only what follows the last
/// `::`, so `Table::waits()` gives `waits`.
pub(crate) fn sought_name(code_text: &str) -> &str {
    let without_call = code_text.strip_suffix("()").unwrap_or(code_text);
    match without_call.rsplit_once("::") {
        Some((_, after_last_path_separator)) => after_last_path_separator,
        None => without_call,
    }
}

/// Whether `line` contains `name` as a whole word, at any of its occurrences. `name` is not empty.
pub(crate) fn contains_name(line: &str, name: &str) -> bool {
    let name_starts_with_word = name.chars().next().is_some_and(is_word_char);
    let name_ends_with_word = name.chars().next_back().is_some_and(is_word_char);
    // Every `char` boundary is tried, not only the occurrences `match_indices` gives, which never
    // overlap: in `xa-a-a`, `a-a` fails at byte 1 and holds at byte 3, inside the first.
    line.char_indices().any(|(start, _)| {
        if !line[start..].starts_with(name) {
            return false;
        }
        let end = start + name.len();
        let free_before =
            !name_starts_with_word || !line[..start].chars().next_back().is_some_and(is_word_char);
        let free_after =
            !name_ends_with_word || !line[end..].chars().next().is_some_and(is_word_char);
        free_before && free_after
    })
}

/// Whether `character` is a word character: `_`, or alphanumeric in Unicode's sense.
fn is_word_char(character: char) -> bool {
    character == '_' || character.is_alphanumeric()
}

/// The hint of the lines `found`, with `lead_in`, for a link whose first line is `line`: the three
/// lines of `found` nearest to `line`, and a count of the rest, as in
/// `; it is on lines 2, 3, 5 and 1 more`. Empty when `found` is (docs/spec.md, "The problems").
pub(crate) fn hint(line: usize, found: &[usize], lead_in: &str) -> String {
    let mut nearest = found.to_vec();
    // Nearest first; of two at the same distance, the lower first.
    nearest.sort_by_key(|&number| (number.abs_diff(line), number));
    nearest.truncate(3);
    nearest.sort_unstable();
    let shown = nearest
        .iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join(", ");
    match found.len() {
        0 => String::new(),
        1 => format!("; {lead_in} line {shown}"),
        2 | 3 => format!("; {lead_in} lines {shown}"),
        count => format!("; {lead_in} lines {shown} and {} more", count - 3),
    }
}

/// The line and column of byte `offset` in `text`, both from 1, the column counted in `char`s.
pub(crate) fn position(text: &str, offset: usize) -> (usize, usize) {
    let before = &text[..offset];
    let line = before.bytes().filter(|&byte| byte == b'\n').count() + 1;
    let line_start = before.rfind('\n').map_or(0, |newline| newline + 1);
    let column = before[line_start..].chars().count() + 1;
    (line, column)
}
