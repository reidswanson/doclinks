//! A link's record: the hash of a text, the record a title holds, the record a link's lines give
//! now, and the candidates of a link that has drifted (docs/spec.md, "The record" and
//! "The problems").

use std::fmt;

use crate::ProblemKind;
use crate::link::LineRange;

/// The hash of `text`: 32-bit FNV-1a over its UTF-8 bytes, every whitespace `char` removed first
/// (docs/spec.md, "The record").
pub(crate) fn hash(text: &str) -> u32 {
    let mut hash = 0x811c_9dc5_u32;
    let mut buffer = [0; 4];
    for character in text.chars().filter(|character| !character.is_whitespace()) {
        for &byte in character.encode_utf8(&mut buffer).as_bytes() {
            hash = (hash ^ u32::from(byte)).wrapping_mul(0x0100_0193);
        }
    }
    hash
}

/// The hash of `lines` joined with nothing between them: a range's hash.
fn hash_of_lines(lines: &[&str]) -> u32 {
    hash(&lines.concat())
}

/// The value of `text` when it is eight lower-case hexadecimal digits, and `None` otherwise.
fn hash_digits(text: &str) -> Option<u32> {
    // Each byte is checked first, since `u32::from_str_radix` would also take a leading `+` and
    // upper-case digits.
    let well_formed = text.len() == 8
        && text
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte));
    if well_formed {
        u32::from_str_radix(text, 16).ok()
    } else {
        None
    }
}

/// A record's hashes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Record {
    /// The first line's hash.
    pub(crate) first: u32,
    /// The range's hash, for a link that does not cover one line.
    pub(crate) range: Option<u32>,
}

/// The record `title` holds for a link over `range`: `Ok(None)` for an empty title, and
/// `Err(ProblemKind::BadRecord)` for a title that is not a record of the link's form.
pub(crate) fn read_record(title: &str, range: &LineRange) -> Result<Option<Record>, ProblemKind> {
    if title.is_empty() {
        return Ok(None);
    }
    let record = if range.covers_one_line() {
        hash_digits(title).map(|first| Record { first, range: None })
    } else {
        title.split_once(' ').and_then(|(first, range_hash)| {
            Some(Record {
                first: hash_digits(first)?,
                range: Some(hash_digits(range_hash)?),
            })
        })
    };
    record.map(Some).ok_or(ProblemKind::BadRecord)
}

/// The record now of `range` in `lines`, every line of the range being in `lines`.
pub(crate) fn record_now(lines: &[&str], range: &LineRange) -> Record {
    Record {
        first: hash(lines[range.first - 1]),
        range: (!range.covers_one_line())
            .then(|| hash_of_lines(&lines[range.first - 1..range.last])),
    }
}

/// The candidates of a link over `range` whose record's first hash is `first`, in rising order.
pub(crate) fn candidates(lines: &[&str], range: &LineRange, first: u32) -> Vec<usize> {
    let extent = range.last - range.first;
    // A first line past the end is no line of the file, so nothing is left out for it.
    (1..=lines.len())
        .filter(|&candidate| candidate != range.first)
        .filter(|&candidate| candidate + extent <= lines.len())
        .filter(|&candidate| hash(lines[candidate - 1]) == first)
        .collect()
}

/// Whether `candidate`, a candidate of a link over `range` with `record`, is exact: the link
/// covers one line, or the lines from `candidate` on, as many as the link's, have the record's
/// range hash.
pub(crate) fn is_exact(
    lines: &[&str],
    range: &LineRange,
    record: &Record,
    candidate: usize,
) -> bool {
    if range.covers_one_line() {
        return true;
    }
    let last = candidate + (range.last - range.first);
    record.range == Some(hash_of_lines(&lines[candidate - 1..last]))
}

/// The exact candidates of a link over `range` with `record`, in rising order: where the recorded
/// lines stand whole.
pub(crate) fn exact_candidates(lines: &[&str], range: &LineRange, record: &Record) -> Vec<usize> {
    candidates(lines, range, record.first)
        .into_iter()
        .filter(|&candidate| is_exact(lines, range, record, candidate))
        .collect()
}

/// The first hash of `title` when it is a record of the other form for a link over `range`: two
/// hashes with a space between them for a link that covers one line, or one hash for a link that
/// does not (docs/spec.md, "The record"); `None` otherwise. Record alone reads it.
pub(crate) fn other_form_first(title: &str, range: &LineRange) -> Option<u32> {
    if range.covers_one_line() {
        let (first, range_hash) = title.split_once(' ')?;
        hash_digits(range_hash)?;
        hash_digits(first)
    } else {
        hash_digits(title)
    }
}

/// The record's text: eight digits, or eight, a space and eight, in lower case with leading
/// zeros.
impl fmt::Display for Record {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:08x}", self.first)?;
        match self.range {
            Some(range) => write!(f, " {range:08x}"),
            None => Ok(()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Record, candidates, hash, is_exact, other_form_first, read_record, record_now};
    use crate::ProblemKind;
    use crate::link::LineRange;

    /// The text of `tests/golden/code/moved.txt`.
    const MOVED: &str = include_str!("../tests/golden/code/moved.txt");

    /// The text of `tests/golden/code/twins.txt`.
    const TWINS: &str = include_str!("../tests/golden/code/twins.txt");

    /// The lines from `first` to `last`, both from 1.
    fn range(first: usize, last: usize) -> LineRange {
        LineRange { first, last }
    }

    /// The lines of `text`, split as the check splits a target's.
    fn lines_of(text: &str) -> Vec<&str> {
        text.lines().collect()
    }

    #[test]
    fn hash_of_the_known_texts() {
        // docs/spec.md, "The record": the table of hashes.
        for (text, expected) in [
            ("", 0x811c_9dc5),
            ("a", 0xe40c_292c),
            ("foobar", 0xbf9c_f968),
            ("foo bar", 0xbf9c_f968),
            ("f\too\nbar", 0xbf9c_f968),
        ] {
            assert_eq!(hash(text), expected, "the hash of {text:?}");
        }
    }

    #[test]
    fn hash_drops_every_whitespace_char() {
        // A no-break space, an em space and a carriage return, each whitespace to
        // `char::is_whitespace`, and none of them ASCII's space, tab or line feed.
        let spaced = "a\u{a0}b\u{2003}c\rd";
        assert!(
            ['\u{a0}', '\u{2003}', '\r']
                .iter()
                .all(|c| c.is_whitespace())
        );
        assert_eq!(hash(spaced), hash("abcd"));
    }

    #[test]
    fn hash_reads_utf8_bytes() {
        // `é` is U+00E9, the two bytes C3 A9 in UTF-8. By hand, wrapping at 32 bits:
        //   0x811c9dc5 ^ 0xc3 = 0x811c9d06; * 0x01000193 = 0x460b3072
        //   0x460b3072 ^ 0xa9 = 0x460b30db; * 0x01000193 = 0x1e9de8c1
        // Hashing the code point 0xe9 as one byte would give another value.
        assert_eq!(hash("é"), 0x1e9d_e8c1);
    }

    #[test]
    fn a_range_is_hashed_as_its_lines_joined() {
        // docs/spec.md, "The record": a range's hash is that of its lines joined with nothing
        // between them, and a link that covers one line has only its first line's.
        let lines = lines_of(MOVED);
        assert_eq!(
            record_now(&lines, &range(2, 4)),
            Record {
                first: 0x335f_556c,
                range: Some(0xc273_420e),
            }
        );
        assert_eq!(
            record_now(&lines, &range(6, 6)),
            Record {
                first: 0xf086_7fca,
                range: None,
            }
        );
    }

    #[test]
    fn read_record_reads_each_form() {
        // docs/spec.md, "The record": the form of a title, by whether the link covers one line.
        let bad = Err(ProblemKind::BadRecord);
        let cases = [
            ("", range(2, 4), Ok(None)),
            ("", range(6, 6), Ok(None)),
            // The titles of `records/bad_record.case`, each with its link's range.
            ("the function", range(2, 4), bad.clone()),
            ("335F556C C273420E", range(2, 4), bad.clone()),
            ("335f556c", range(2, 4), bad.clone()),
            ("f0867fca 8adda36b", range(6, 6), bad.clone()),
            ("335f556c  c273420e", range(2, 4), bad.clone()),
            ("f0867fc", range(6, 6), bad.clone()),
            ("f0867fca f0867fca", range(6, 6), bad.clone()),
            // What `u32::from_str_radix` would take, or what a split at whitespace would: a sign,
            // a tab, a trailing space; and a letter that is not hexadecimal, and nine digits.
            ("+0867fca", range(6, 6), bad.clone()),
            ("335f556c +273420e", range(2, 4), bad.clone()),
            ("335f556c\tc273420e", range(2, 4), bad.clone()),
            ("335f556c c273420e ", range(2, 4), bad.clone()),
            ("f0867fcg", range(6, 6), bad.clone()),
            ("f0867fca0", range(6, 6), bad.clone()),
            // The least and the greatest digits.
            (
                "00000000",
                range(1, 1),
                Ok(Some(Record {
                    first: 0,
                    range: None,
                })),
            ),
            (
                "ffffffff ffffffff",
                range(1, 2),
                Ok(Some(Record {
                    first: 0xffff_ffff,
                    range: Some(0xffff_ffff),
                })),
            ),
            // `#L6-L6` covers one line, as `#L6` does.
            (
                "f0867fca",
                range(6, 6),
                Ok(Some(Record {
                    first: 0xf086_7fca,
                    range: None,
                })),
            ),
        ];
        for (title, link_range, expected) in cases {
            assert_eq!(
                read_record(title, &link_range),
                expected,
                "the title {title:?} on lines {}-{}",
                link_range.first,
                link_range.last
            );
        }
    }

    #[test]
    fn a_record_of_the_other_form_gives_its_first_hash() {
        // docs/spec.md, "The record": a link that covers one line with two hashes, or a range
        // with one, holds a record of the other form, whose first hash is the first of them.
        let first = Some(0xf086_7fca);
        for (title, link_range, expected) in [
            ("f0867fca", range(6, 8), first),
            ("f0867fca 8adda36b", range(6, 6), first),
            // Each over its own form is a record, not one of the other form.
            ("f0867fca", range(6, 6), None),
            ("f0867fca 8adda36b", range(6, 8), None),
            ("", range(6, 6), None),
            ("", range(6, 8), None),
            ("the function", range(6, 6), None),
            ("the function", range(6, 8), None),
            // Upper case, and two spaces, are a record of neither form.
            ("F0867FCA", range(6, 8), None),
            ("f0867fca  8adda36b", range(6, 6), None),
        ] {
            assert_eq!(
                other_form_first(title, &link_range),
                expected,
                "the title {title:?} on lines {}-{}",
                link_range.first,
                link_range.last
            );
        }
    }

    #[test]
    fn a_record_is_written_with_leading_zeros() {
        let ranged = Record {
            first: 0x1f,
            range: Some(0),
        };
        assert_eq!(ranged.to_string(), "0000001f 00000000");
        let one_line = Record {
            first: 0x1f,
            range: None,
        };
        assert_eq!(one_line.to_string(), "0000001f");
    }

    #[test]
    fn candidates_leave_out_the_first_line_and_what_would_not_fit() {
        // `}` is on lines 4 and 8 of `moved.txt`, whose last line is 8; its hash is `f80c48a8`.
        let lines = lines_of(MOVED);
        let closing_brace = 0xf80c_48a8;
        // docs/spec.md, "The problems": a candidate is not the link's first line, and the
        // range moved to it does not pass the file's last line.
        for (link_range, expected) in [
            (range(2, 2), vec![4, 8]),
            (range(4, 4), vec![8]),
            (range(2, 4), vec![4]),
            // A range of two lines at line 8 would end on line 9, one past the last.
            (range(2, 3), vec![4]),
            // A first line past the end is not in the file, so it leaves out no line.
            (range(9, 9), vec![4, 8]),
        ] {
            assert_eq!(
                candidates(&lines, &link_range, closing_brace),
                expected,
                "a link over lines {}-{}",
                link_range.first,
                link_range.last
            );
        }
    }

    #[test]
    fn an_exact_candidate_has_the_recorded_range() {
        // docs/spec.md, "The problems": a candidate is exact when the link covers one line, or
        // when the lines from it on, as many as the link's, have the record's range hash.
        // `fn new() -> Self {` is on lines 1 and 5 of `twins.txt`, its hash `a400fd2c`; lines 5
        // to 7 hash to `afa4a294`, and lines 1 to 3 to another value.
        let lines = lines_of(TWINS);
        let ranged = Record {
            first: 0xa400_fd2c,
            range: Some(0xafa4_a294),
        };
        assert!(is_exact(&lines, &range(1, 3), &ranged, 5));
        assert!(!is_exact(&lines, &range(1, 3), &ranged, 1));

        // A link that covers one line has no range hash to tell its candidates apart: a link on
        // line 3 recorded with the hash of `fn new() -> Self {` has lines 1 and 5, both exact.
        let one_line = Record {
            first: 0xa400_fd2c,
            range: None,
        };
        let link_range = range(3, 3);
        let found = candidates(&lines, &link_range, one_line.first);
        assert_eq!(found, vec![1, 5]);
        for candidate in found {
            assert!(
                is_exact(&lines, &link_range, &one_line, candidate),
                "line {candidate}"
            );
        }
    }
}
