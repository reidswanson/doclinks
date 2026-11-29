//! The tests of fix and record (docs/spec.md, "Fixing and recording"): each page before and
//! after, the whole list of what each operation acted on, and the line listed for each.
//!
//! Each row of `fix_rewrites_each_row` and `record_rewrites_each_row` is a temporary directory
//! holding `code.txt`, with the text of `tests/golden/code/moved.txt`; `repeats.txt` and
//! `twins.txt`, with the texts of the files of those names there; and `page.md`, with the row's
//! text. Each row has a number, which a failure names; the numbers are labels, and are not
//! consecutive.

use std::path::{Path, PathBuf};

use doclinks::{
    Action, Changed, Error, NameRule, Options, RecordTarget, Records, Report, Rewrite, Was,
    check_files, fix_files, fix_tree, record_files,
};
use tempfile::TempDir;

/// The text of `tests/golden/code/moved.txt`, which a row's `code.txt` holds.
const MOVED: &str = include_str!("golden/code/moved.txt");

/// The text of `tests/golden/code/repeats.txt`: `one`, five lines of `two`, and `one`.
const REPEATS: &str = include_str!("golden/code/repeats.txt");

/// The text of `tests/golden/code/twins.txt`: two functions whose first lines are the same.
const TWINS: &str = include_str!("golden/code/twins.txt");

/// The default settings, written out, so that a row checks them and not `Options::default()`.
const DEFAULTS: Options = Options {
    name: NameRule::FirstLine,
    records: Records::Required,
};

/// Row 15's page: one link to lines 2 to 4 of `code.txt`, with no record.
const UNRECORDED_PAGE: &str = "[`waits`](code.txt#L2-L4)\n";

/// Row 15's page afterwards.
const RECORDED_PAGE: &str = "[`waits`](code.txt#L2-L4 \"335f556c c273420e\")\n";

/// Row 28's page: row 15's line three times, on three lines.
const THREE_LINES: &str = "[`waits`](code.txt#L2-L4)\n\
                           [`waits`](code.txt#L2-L4)\n\
                           [`waits`](code.txt#L2-L4)\n";

/// Row 1's page: a link whose recorded lines moved down one line, whole.
const MOVED_PAGE: &str = "[`waits`](code.txt#L1-L3 \"335f556c c273420e\")\n";

/// Row 1's page afterwards.
const FIXED_PAGE: &str = "[`waits`](code.txt#L2-L4 \"335f556c c273420e\")\n";

/// Writes `text` to the file `name` under `root`.
fn write(root: &Path, name: &str, text: &str) {
    std::fs::write(root.join(name), text).expect("a test's file can be written");
}

/// The text of the file `name` under `root`.
fn read(root: &Path, name: &str) -> String {
    std::fs::read_to_string(root.join(name)).expect("a test's file can be read")
}

/// A new temporary directory holding `code.txt`, `repeats.txt` and `twins.txt`, and no page.
fn code_tree() -> TempDir {
    let directory = TempDir::new().expect("a temporary directory can be made");
    write(directory.path(), "code.txt", MOVED);
    write(directory.path(), "repeats.txt", REPEATS);
    write(directory.path(), "twins.txt", TWINS);
    directory
}

/// `code_tree` with `page.md` holding `page`.
fn tree(page: &str) -> TempDir {
    let directory = code_tree();
    write(directory.path(), "page.md", page);
    directory
}

/// The file argument `page.md`.
fn page_md() -> Vec<PathBuf> {
    vec![PathBuf::from("page.md")]
}

/// The one target `page.md`, at `line` or at every line.
fn page_target(line: Option<usize>) -> Vec<RecordTarget> {
    vec![RecordTarget {
        file: PathBuf::from("page.md"),
        line,
    }]
}

/// A rewrite of the link of `page.md` at `line` and `column`, written.
fn at(line: usize, column: usize, destination: &str, action: Action) -> Rewrite {
    Rewrite {
        file: "page.md".to_owned(),
        line,
        column,
        destination: destination.to_owned(),
        action,
        written: true,
    }
}

/// `rewrite`, not written.
fn not_written(rewrite: Rewrite) -> Rewrite {
    Rewrite {
        written: false,
        ..rewrite
    }
}

/// A move to `fragment` whose lines are the recorded ones.
fn moved(fragment: &str) -> Action {
    Action::Moved {
        fragment: fragment.to_owned(),
        changed: false,
    }
}

/// A move to `fragment` whose lines are not the recorded ones.
fn moved_changed(fragment: &str) -> Action {
    Action::Moved {
        fragment: fragment.to_owned(),
        changed: true,
    }
}

/// A new title `record`, given a link that was `was`.
fn recorded(record: &str, was: Was) -> Action {
    Action::Recorded {
        record: record.to_owned(),
        was,
    }
}

/// One row of fix: the page, what it is afterwards, and what fix returns.
struct FixRow {
    /// The row's number, a label that a failure names.
    number: u32,
    /// The text of `page.md`.
    page: &'static str,
    /// The text of `page.md` afterwards, or `None` when its bytes are as they were.
    after: Option<&'static str>,
    /// The whole list fix returns.
    actions: Vec<Rewrite>,
    /// The report of `check_files` on the page afterwards, under the defaults, when the row
    /// checks it.
    report: Option<Report>,
}

#[test]
#[expect(
    clippy::too_many_lines,
    reason = "one table of rows, each a page before and after"
)]
fn fix_rewrites_each_row() {
    let rows = vec![
        FixRow {
            number: 1,
            page: MOVED_PAGE,
            after: Some(FIXED_PAGE),
            actions: vec![at(1, 1, "code.txt#L1-L3", moved("L2-L4"))],
            report: None,
        },
        FixRow {
            number: 2,
            page: "[`waits`](code.txt#L7 \"335f556c\")\n",
            after: Some("[`waits`](code.txt#L2 \"335f556c\")\n"),
            actions: vec![at(1, 1, "code.txt#L7", moved("L2"))],
            report: None,
        },
        // A fragment with a `-` keeps it, though it covers one line.
        FixRow {
            number: 3,
            page: "[`waits`](code.txt#L7-L7 \"335f556c\")\n",
            after: Some("[`waits`](code.txt#L2-L2 \"335f556c\")\n"),
            actions: vec![at(1, 1, "code.txt#L7-L7", moved("L2-L2"))],
            report: None,
        },
        // Past the end.
        FixRow {
            number: 4,
            page: "[`waits`](code.txt#L9-L11 \"335f556c c273420e\")\n",
            after: Some("[`waits`](code.txt#L2-L4 \"335f556c c273420e\")\n"),
            actions: vec![at(1, 1, "code.txt#L9-L11", moved("L2-L4"))],
            report: None,
        },
        // A destination in angle brackets keeps them.
        FixRow {
            number: 5,
            page: "[`waits`](<code.txt#L1-L3> \"335f556c c273420e\")\n",
            after: Some("[`waits`](<code.txt#L2-L4> \"335f556c c273420e\")\n"),
            actions: vec![at(1, 1, "code.txt#L1-L3", moved("L2-L4"))],
            report: None,
        },
        // Moved and changed: its one candidate, line 2, is not exact. The title is left, so a
        // check then finds the link changed, with no problem.
        FixRow {
            number: 6,
            page: "[`waits`](code.txt#L1-L3 \"335f556c 860bc816\")\n",
            after: Some("[`waits`](code.txt#L2-L4 \"335f556c 860bc816\")\n"),
            actions: vec![at(1, 1, "code.txt#L1-L3", moved_changed("L2-L4"))],
            report: Some(Report {
                files: 1,
                links: 1,
                problems: Vec::new(),
                changed: vec![Changed {
                    file: "page.md".to_owned(),
                    line: 1,
                    column: 1,
                    destination: "code.txt#L2-L4".to_owned(),
                    first: 2,
                    last: 4,
                }],
            }),
        },
        // Five candidates, each exact, since the link covers one line.
        FixRow {
            number: 7,
            page: "[`one`](repeats.txt#L1 \"be248829\")\n",
            after: None,
            actions: Vec::new(),
            report: None,
        },
        // No candidate.
        FixRow {
            number: 8,
            page: "[`waits`](code.txt#L2-L4 \"8f49a84d c273420e\")\n",
            after: None,
            actions: Vec::new(),
            report: None,
        },
        // No record.
        FixRow {
            number: 9,
            page: UNRECORDED_PAGE,
            after: None,
            actions: Vec::new(),
            report: None,
        },
        // Right.
        FixRow {
            number: 10,
            page: FIXED_PAGE,
            after: None,
            actions: Vec::new(),
            report: None,
        },
        // A reference link is acted on and not rewritten.
        FixRow {
            number: 11,
            page: "[`waits`][w]\n\n[w]: code.txt#L1-L3 \"335f556c c273420e\"\n",
            after: None,
            actions: vec![not_written(at(1, 1, "code.txt#L1-L3", moved("L2-L4")))],
            report: None,
        },
        // The parser gives the destination as `code.txt#L1-L3`, which is not in the page's text.
        FixRow {
            number: 12,
            page: "[`waits`](code.txt#L&#49;-L3 \"335f556c c273420e\")\n",
            after: None,
            actions: vec![not_written(at(1, 1, "code.txt#L1-L3", moved("L2-L4")))],
            report: None,
        },
        // Two links on one line, ending with `\r\n`: both rewritten, the `\r\n` kept.
        FixRow {
            number: 13,
            page: "a [`waits`](code.txt#L1-L3 \"335f556c c273420e\") b \
                   [`waits`](code.txt#L7 \"335f556c\") c\r\n",
            after: Some(
                "a [`waits`](code.txt#L2-L4 \"335f556c c273420e\") b \
                 [`waits`](code.txt#L2 \"335f556c\") c\r\n",
            ),
            actions: vec![
                at(1, 3, "code.txt#L1-L3", moved("L2-L4")),
                at(1, 51, "code.txt#L7", moved("L2")),
            ],
            report: None,
        },
        // Fix does not look at the name: `twice` is on no line of 2 to 4.
        FixRow {
            number: 14,
            page: "[`twice`](code.txt#L1-L3 \"335f556c c273420e\")\n",
            after: Some("[`twice`](code.txt#L2-L4 \"335f556c c273420e\")\n"),
            actions: vec![at(1, 1, "code.txt#L1-L3", moved("L2-L4"))],
            report: None,
        },
        // Two candidates, lines 1 and 5, of which line 5 alone is exact.
        FixRow {
            number: 29,
            page: "[`new`](twins.txt#L2-L4 \"a400fd2c afa4a294\")\n",
            after: Some("[`new`](twins.txt#L5-L7 \"a400fd2c afa4a294\")\n"),
            actions: vec![at(1, 1, "twins.txt#L2-L4", moved("L5-L7"))],
            report: None,
        },
        // Two candidates, and neither exact.
        FixRow {
            number: 30,
            page: "[`new`](twins.txt#L2-L4 \"a400fd2c 860bc816\")\n",
            after: None,
            actions: Vec::new(),
            report: None,
        },
        // The first line right and the last past the end, with line 1 a candidate.
        FixRow {
            number: 31,
            page: "[`new`](twins.txt#L5-L9 \"a400fd2c afa4a294\")\n",
            after: None,
            actions: Vec::new(),
            report: None,
        },
        // One candidate, line 1, since a range of five lines at line 5 would pass the end.
        FixRow {
            number: 36,
            page: "[`new`](twins.txt#L2-L6 \"a400fd2c 860bc816\")\n",
            after: Some("[`new`](twins.txt#L1-L5 \"a400fd2c 860bc816\")\n"),
            actions: vec![at(1, 1, "twins.txt#L2-L6", moved_changed("L1-L5"))],
            report: None,
        },
        // Row 36's link, under a link that starts on its one candidate: the candidate is taken.
        FixRow {
            number: 37,
            page: "[`new`](twins.txt#L1-L3 \"a400fd2c 471c6995\")\n\
                   [`new`](twins.txt#L2-L6 \"a400fd2c 860bc816\")\n",
            after: None,
            actions: Vec::new(),
            report: None,
        },
        // Problem 12, the recorded lines whole at line 5: its first line holds the recorded text,
        // so fix leaves it.
        FixRow {
            number: 38,
            page: "[`new`](twins.txt#L1-L3 \"a400fd2c afa4a294\")\n",
            after: None,
            actions: Vec::new(),
            report: None,
        },
        // A link to one line whose one candidate, line 6, is taken by the link above it.
        FixRow {
            number: 42,
            page: "[`twice`](code.txt#L6 \"f0867fca\")\n\
                   [`waits`](code.txt#L7 \"f0867fca\")\n",
            after: None,
            actions: Vec::new(),
            report: None,
        },
        // A record of the other form is problem 5, though read as a first hash it would have
        // one candidate, line 2.
        FixRow {
            number: 44,
            page: "[`waits`](code.txt#L6-L8 \"335f556c\")\n",
            after: None,
            actions: Vec::new(),
            report: None,
        },
        // A file that is not there: problem 6, and not an error of fix.
        FixRow {
            number: 45,
            page: "[`waits`](gone.txt#L1 \"335f556c\")\n",
            after: None,
            actions: Vec::new(),
            report: None,
        },
        // Row 36's link, under a link that starts on line 1 of another file: the candidate is
        // taken only by a link with the same path.
        FixRow {
            number: 46,
            page: "[`new`](twins.txt#L2-L6 \"a400fd2c 860bc816\")\n\
                   [`one`](repeats.txt#L1)\n",
            after: Some(
                "[`new`](twins.txt#L1-L5 \"a400fd2c 860bc816\")\n\
                 [`one`](repeats.txt#L1)\n",
            ),
            actions: vec![at(1, 1, "twins.txt#L2-L6", moved_changed("L1-L5"))],
            report: None,
        },
        // Row 29's link, under a link that starts on its exact candidate, line 5: a move to an
        // exact candidate of a link that does not cover one line is made though the line is taken.
        FixRow {
            number: 49,
            page: "[`new`](twins.txt#L5-L7 \"a400fd2c afa4a294\")\n\
                   [`new`](twins.txt#L2-L4 \"a400fd2c afa4a294\")\n",
            after: Some(
                "[`new`](twins.txt#L5-L7 \"a400fd2c afa4a294\")\n\
                 [`new`](twins.txt#L5-L7 \"a400fd2c afa4a294\")\n",
            ),
            actions: vec![at(2, 1, "twins.txt#L2-L4", moved("L5-L7"))],
            report: None,
        },
        // The destination's fragment is written with a character reference, so the one `#L1-L3`
        // of the page's text is in the link's text. The edit there leaves the destination as it
        // was, fails its check, and is undone.
        FixRow {
            number: 50,
            page: "[`#L1-L3`](code.txt#L&#49;-L3 \"335f556c c273420e\")\n",
            after: None,
            actions: vec![not_written(at(1, 1, "code.txt#L1-L3", moved("L2-L4")))],
            report: None,
        },
        // A range that ends before it starts: problem 2, though its first line's text has a
        // candidate.
        FixRow {
            number: 51,
            page: "[`waits`](code.txt#L4-L2 \"335f556c c273420e\")\n",
            after: None,
            actions: Vec::new(),
            report: None,
        },
        // Two links on one line, the first of which gets a shorter fragment: the edits are made
        // from the last link to the first, so that the first's does not move the second's bytes.
        FixRow {
            number: 52,
            page: "a [`waits`](code.txt#L9-L11 \"335f556c c273420e\") b \
                   [`waits`](code.txt#L7 \"335f556c\") c\n",
            after: Some(
                "a [`waits`](code.txt#L2-L4 \"335f556c c273420e\") b \
                 [`waits`](code.txt#L2 \"335f556c\") c\n",
            ),
            actions: vec![
                at(1, 3, "code.txt#L9-L11", moved("L2-L4")),
                at(1, 52, "code.txt#L7", moved("L2")),
            ],
            report: None,
        },
        // Row 13's two links in the other order. A line is taken on the page as it was read: the
        // second link moves onto line 2, the first's candidate, and the first is moved all the
        // same, though the edits are made from the last link to the first.
        FixRow {
            number: 57,
            page: "a [`waits`](code.txt#L7 \"335f556c\") b \
                   [`waits`](code.txt#L1-L3 \"335f556c c273420e\") c\n",
            after: Some(
                "a [`waits`](code.txt#L2 \"335f556c\") b \
                 [`waits`](code.txt#L2-L4 \"335f556c c273420e\") c\n",
            ),
            actions: vec![
                at(1, 3, "code.txt#L7", moved("L2")),
                at(1, 39, "code.txt#L1-L3", moved("L2-L4")),
            ],
            report: None,
        },
        // The same rule from its other side: the second link starts on line 2, the first's
        // candidate, as the page was read, but it is off its record there, so it takes no line,
        // and both move.
        FixRow {
            number: 58,
            page: "[`waits`](code.txt#L7 \"335f556c\")\n\
                   [`waits`](code.txt#L2-L4 \"f0867fca 8adda36b\")\n",
            after: Some(
                "[`waits`](code.txt#L2 \"335f556c\")\n\
                 [`waits`](code.txt#L6-L8 \"f0867fca 8adda36b\")\n",
            ),
            actions: vec![
                at(1, 1, "code.txt#L7", moved("L2")),
                at(2, 1, "code.txt#L2-L4", moved("L6-L8")),
            ],
            report: None,
        },
        // Two links to one line whose lines changed places: each starts on the other's one
        // candidate and is off its record there, so neither line is taken, and both move.
        FixRow {
            number: 66,
            page: "[`waits`](code.txt#L6 \"335f556c\")\n\
                   [`twice`](code.txt#L2 \"f0867fca\")\n",
            after: Some(
                "[`waits`](code.txt#L2 \"335f556c\")\n\
                 [`twice`](code.txt#L6 \"f0867fca\")\n",
            ),
            actions: vec![
                at(1, 1, "code.txt#L6", moved("L2")),
                at(2, 1, "code.txt#L2", moved("L6")),
            ],
            report: None,
        },
        // Row 42's page, the first link's title no record: a link with a title that is not its
        // record has no record, and takes its line as one with no title does.
        FixRow {
            number: 67,
            page: "[`twice`](code.txt#L6 \"the function\")\n\
                   [`waits`](code.txt#L7 \"f0867fca\")\n",
            after: None,
            actions: Vec::new(),
            report: None,
        },
        // Row 67's page, the first link's title a record of the other form, whose first hash is
        // not line 6's: it is no record either, so the link takes its line and is not read as
        // one that is off its record.
        FixRow {
            number: 68,
            page: "[`twice`](code.txt#L6 \"335f556c c273420e\")\n\
                   [`waits`](code.txt#L7 \"f0867fca\")\n",
            after: None,
            actions: Vec::new(),
            report: None,
        },
        // Row 36's link, under a link with no title that starts on its one candidate: a link
        // takes a line whether or not it has a record.
        FixRow {
            number: 59,
            page: "[`new`](twins.txt#L1-L3)\n\
                   [`new`](twins.txt#L2-L6 \"a400fd2c 860bc816\")\n",
            after: None,
            actions: Vec::new(),
            report: None,
        },
        // A range that ends before it starts, problem 2, takes no line, though its fragment
        // starts with the candidate's line.
        FixRow {
            number: 60,
            page: "[`waits`](code.txt#L2-L1)\n\
                   [`waits`](code.txt#L7 \"335f556c\")\n",
            after: Some(
                "[`waits`](code.txt#L2-L1)\n\
                 [`waits`](code.txt#L2 \"335f556c\")\n",
            ),
            actions: vec![at(2, 1, "code.txt#L7", moved("L2"))],
            report: None,
        },
        // The fragment's text is in the link's text too: the last occurrence is the one edited.
        FixRow {
            number: 61,
            page: "[`#L1-L3`](code.txt#L1-L3 \"335f556c c273420e\")\n",
            after: Some("[`#L1-L3`](code.txt#L2-L4 \"335f556c c273420e\")\n"),
            actions: vec![at(1, 1, "code.txt#L1-L3", moved("L2-L4"))],
            report: None,
        },
    ];
    for row in rows {
        let number = row.number;
        let tree = tree(row.page);
        let actions = fix_files(tree.path(), &page_md())
            .unwrap_or_else(|error| panic!("row {number}: fix fails: {error}"));
        assert_eq!(actions, row.actions, "the actions of row {number}");
        assert_eq!(
            read(tree.path(), "page.md"),
            row.after.unwrap_or(row.page),
            "the page of row {number} afterwards"
        );
        if let Some(report) = row.report {
            let actual = check_files(tree.path(), &page_md(), &DEFAULTS)
                .unwrap_or_else(|error| panic!("row {number}: the check fails: {error}"));
            assert_eq!(actual, report, "the check of row {number} afterwards");
        }
    }
}

/// One row of record: the page, the settings and the target's line, what the page is
/// afterwards, and what record returns.
struct RecordRow {
    /// The row's number, a label that a failure names.
    number: u32,
    /// The text of `page.md`.
    page: &'static str,
    /// The settings record is run under.
    options: Options,
    /// The line of the one target `page.md`, or `None` for every line.
    line: Option<usize>,
    /// The text of `page.md` afterwards, or `None` when its bytes are as they were.
    after: Option<&'static str>,
    /// The whole list record returns.
    actions: Vec<Rewrite>,
    /// The report of `check_files` on the page afterwards, under the defaults, when the row
    /// checks it.
    report: Option<Report>,
}

impl RecordRow {
    /// A row under the defaults, with the target `page.md` and no line.
    fn new(
        number: u32,
        page: &'static str,
        after: Option<&'static str>,
        actions: Vec<Rewrite>,
    ) -> Self {
        Self {
            number,
            page,
            options: DEFAULTS,
            line: None,
            after,
            actions,
            report: None,
        }
    }
}

#[test]
#[expect(
    clippy::too_many_lines,
    reason = "one table of rows, each a page before and after"
)]
fn record_rewrites_each_row() {
    let range_record = "335f556c c273420e";
    let unnamed = Options {
        name: NameRule::Off,
        records: Records::Required,
    };
    let rows = vec![
        // A record is given, and the check afterwards finds nothing.
        RecordRow {
            report: Some(Report {
                files: 1,
                links: 1,
                problems: Vec::new(),
                changed: Vec::new(),
            }),
            ..RecordRow::new(
                15,
                UNRECORDED_PAGE,
                Some(RECORDED_PAGE),
                vec![at(
                    1,
                    1,
                    "code.txt#L2-L4",
                    recorded(range_record, Was::Unrecorded),
                )],
            )
        },
        RecordRow::new(
            16,
            "[`twice`](code.txt#L6)\n",
            Some("[`twice`](code.txt#L6 \"f0867fca\")\n"),
            vec![at(
                1,
                1,
                "code.txt#L6",
                recorded("f0867fca", Was::Unrecorded),
            )],
        ),
        // Changed.
        RecordRow::new(
            17,
            "[`waits`](code.txt#L2-L4 \"335f556c 860bc816\")\n",
            Some(RECORDED_PAGE),
            vec![at(
                1,
                1,
                "code.txt#L2-L4",
                recorded(range_record, Was::Changed),
            )],
        ),
        // Problem 12, the recorded lines whole at line 5: record takes the link's own lines, as for
        // a changed link.
        RecordRow::new(
            65,
            "[`new`](twins.txt#L1-L3 \"a400fd2c afa4a294\")\n",
            Some("[`new`](twins.txt#L1-L3 \"a400fd2c 471c6995\")\n"),
            vec![at(
                1,
                1,
                "twins.txt#L1-L3",
                recorded("a400fd2c 471c6995", Was::Changed),
            )],
        ),
        // Drifted, with no candidate.
        RecordRow::new(
            18,
            "[`waits`](code.txt#L2-L4 \"8f49a84d c273420e\")\n",
            Some(RECORDED_PAGE),
            vec![at(
                1,
                1,
                "code.txt#L2-L4",
                recorded(range_record, Was::Drifted),
            )],
        ),
        // Drifted, with a candidate: it moved, and record leaves it.
        RecordRow::new(19, MOVED_PAGE, None, Vec::new()),
        // The name is not on the line.
        RecordRow::new(20, "[`twice`](code.txt#L2-L4)\n", None, Vec::new()),
        // A title that is no record.
        RecordRow::new(
            21,
            "[`waits`](code.txt#L2-L4 \"the function\")\n",
            None,
            Vec::new(),
        ),
        // Right: its title is its record now.
        RecordRow::new(22, RECORDED_PAGE, None, Vec::new()),
        // The title goes after the `>`.
        RecordRow::new(
            23,
            "[`waits`](<code.txt#L2-L4>)\n",
            Some("[`waits`](<code.txt#L2-L4> \"335f556c c273420e\")\n"),
            vec![at(
                1,
                1,
                "code.txt#L2-L4",
                recorded(range_record, Was::Unrecorded),
            )],
        ),
        // A reference link is acted on and not rewritten.
        RecordRow::new(
            24,
            "[`waits`][w]\n\n[w]: code.txt#L2-L4\n",
            None,
            vec![not_written(at(
                1,
                1,
                "code.txt#L2-L4",
                recorded(range_record, Was::Unrecorded),
            ))],
        ),
        // An empty title written out: a title inserted after the fragment gives a link with two,
        // which fails the edit's check.
        RecordRow::new(
            25,
            "[`waits`](code.txt#L2-L4 \"\")\n",
            None,
            vec![not_written(at(
                1,
                1,
                "code.txt#L2-L4",
                recorded(range_record, Was::Unrecorded),
            ))],
        ),
        // The text's `#L2-L4` is not the one edited.
        RecordRow {
            options: unnamed,
            ..RecordRow::new(
                26,
                "[see #L2-L4](code.txt#L2-L4)\n",
                Some("[see #L2-L4](code.txt#L2-L4 \"335f556c c273420e\")\n"),
                vec![at(
                    1,
                    1,
                    "code.txt#L2-L4",
                    recorded(range_record, Was::Unrecorded),
                )],
            )
        },
        // Record acts whatever the `records` setting is.
        RecordRow {
            options: Options {
                name: NameRule::FirstLine,
                records: Records::Optional,
            },
            ..RecordRow::new(
                27,
                UNRECORDED_PAGE,
                Some(RECORDED_PAGE),
                vec![at(
                    1,
                    1,
                    "code.txt#L2-L4",
                    recorded(range_record, Was::Unrecorded),
                )],
            )
        },
        RecordRow::new(
            28,
            THREE_LINES,
            Some(
                "[`waits`](code.txt#L2-L4 \"335f556c c273420e\")\n\
                 [`waits`](code.txt#L2-L4 \"335f556c c273420e\")\n\
                 [`waits`](code.txt#L2-L4 \"335f556c c273420e\")\n",
            ),
            (1..=3)
                .map(|line| {
                    at(
                        line,
                        1,
                        "code.txt#L2-L4",
                        recorded(range_record, Was::Unrecorded),
                    )
                })
                .collect(),
        ),
        // A target with a line records the links that start on it alone.
        RecordRow {
            line: Some(2),
            ..RecordRow::new(
                32,
                THREE_LINES,
                Some(
                    "[`waits`](code.txt#L2-L4)\n\
                     [`waits`](code.txt#L2-L4 \"335f556c c273420e\")\n\
                     [`waits`](code.txt#L2-L4)\n",
                ),
                vec![at(
                    2,
                    1,
                    "code.txt#L2-L4",
                    recorded(range_record, Was::Unrecorded),
                )],
            )
        },
        // Two links start on the target's line.
        RecordRow {
            line: Some(1),
            ..RecordRow::new(
                33,
                "[`waits`](code.txt#L2-L4) and [`twice`](code.txt#L6)\n",
                Some(
                    "[`waits`](code.txt#L2-L4 \"335f556c c273420e\") and \
                     [`twice`](code.txt#L6 \"f0867fca\")\n",
                ),
                vec![
                    at(
                        1,
                        1,
                        "code.txt#L2-L4",
                        recorded(range_record, Was::Unrecorded),
                    ),
                    at(1, 31, "code.txt#L6", recorded("f0867fca", Was::Unrecorded)),
                ],
            )
        },
        // Changed, its title written with a character reference, which is not in the page's
        // text as the parser gives it.
        RecordRow::new(
            35,
            "[`waits`](code.txt#L2-L4 \"335f556c&#32;860bc816\")\n",
            None,
            vec![not_written(at(
                1,
                1,
                "code.txt#L2-L4",
                recorded(range_record, Was::Changed),
            ))],
        ),
        // A line's record on a range.
        RecordRow::new(
            39,
            "[`twice`](code.txt#L6-L8 \"f0867fca\")\n",
            Some("[`twice`](code.txt#L6-L8 \"f0867fca 8adda36b\")\n"),
            vec![at(
                1,
                1,
                "code.txt#L6-L8",
                recorded("f0867fca 8adda36b", Was::Unrecorded),
            )],
        ),
        // A range's record on a line.
        RecordRow::new(
            40,
            "[`twice`](code.txt#L6 \"f0867fca 8adda36b\")\n",
            Some("[`twice`](code.txt#L6 \"f0867fca\")\n"),
            vec![at(
                1,
                1,
                "code.txt#L6",
                recorded("f0867fca", Was::Unrecorded),
            )],
        ),
        // A record of the other form whose hash is not the first line's.
        RecordRow::new(
            41,
            "[`twice`](code.txt#L6-L8 \"335f556c\")\n",
            None,
            Vec::new(),
        ),
        // The old title's text is in the link's text too, and is not the occurrence replaced.
        RecordRow {
            options: unnamed,
            ..RecordRow::new(
                43,
                "[`335f556c 860bc816`](code.txt#L2-L4 \"335f556c 860bc816\")\n",
                Some("[`335f556c 860bc816`](code.txt#L2-L4 \"335f556c c273420e\")\n"),
                vec![at(
                    1,
                    1,
                    "code.txt#L2-L4",
                    recorded(range_record, Was::Changed),
                )],
            )
        },
        // Past the end: problem 8, and its record now is not defined.
        RecordRow::new(47, "[`waits`](code.txt#L9-L11)\n", None, Vec::new()),
        // A file that is not there: problem 6, and not an error of record.
        RecordRow::new(48, "[`waits`](gone.txt#L1)\n", None, Vec::new()),
        // Drifted with no candidate, and the name is not on the line. The check gives problem 9,
        // which comes before problem 10, but record looks at each row's condition, and row 10's
        // holds.
        RecordRow::new(
            53,
            "[`twice`](code.txt#L2-L4 \"8f49a84d c273420e\")\n",
            None,
            Vec::new(),
        ),
        // A range that ends before it starts: problem 2.
        RecordRow::new(54, "[`waits`](code.txt#L4-L2)\n", None, Vec::new()),
        // Row 26's page with the name rule on: the text is not one code span, problem 3.
        RecordRow::new(55, "[see #L2-L4](code.txt#L2-L4)\n", None, Vec::new()),
        // The target's line has a code link, which record does not act on: not an error.
        RecordRow {
            line: Some(1),
            ..RecordRow::new(56, RECORDED_PAGE, None, Vec::new())
        },
        // The first line is in the file and the last is past the end: problem 8, and its record
        // now is not defined.
        RecordRow::new(62, "[`waits`](code.txt#L2-L9)\n", None, Vec::new()),
        // The name is empty: problem 4.
        RecordRow::new(63, "[`()`](code.txt#L2-L4)\n", None, Vec::new()),
        // The destination's `#` is written with a character reference, so the one `#L2-L4` of the
        // page's text is in the link's text. The title inserted there leaves the link with none,
        // fails its check, and is undone.
        RecordRow {
            options: unnamed,
            ..RecordRow::new(
                64,
                "[see #L2-L4](code.txt&#35;L2-L4)\n",
                None,
                vec![not_written(at(
                    1,
                    1,
                    "code.txt#L2-L4",
                    recorded(range_record, Was::Unrecorded),
                ))],
            )
        },
    ];
    for row in rows {
        let number = row.number;
        let tree = tree(row.page);
        let actions = record_files(tree.path(), &page_target(row.line), &row.options)
            .unwrap_or_else(|error| panic!("row {number}: record fails: {error}"));
        assert_eq!(actions, row.actions, "the actions of row {number}");
        assert_eq!(
            read(tree.path(), "page.md"),
            row.after.unwrap_or(row.page),
            "the page of row {number} afterwards"
        );
        if let Some(report) = row.report {
            let actual = check_files(tree.path(), &page_md(), &DEFAULTS)
                .unwrap_or_else(|error| panic!("row {number}: the check fails: {error}"));
            assert_eq!(actual, report, "the check of row {number} afterwards");
        }
    }

    // Row 34: a target whose line has no code link is an error, and the page is as it was.
    let tree = tree(UNRECORDED_PAGE);
    let error = record_files(tree.path(), &page_target(Some(2)), &DEFAULTS)
        .expect_err("row 34: line 2 has no code link");
    assert!(
        matches!(&error, Error::NoLinkOnLine { path, line: 2 } if path == Path::new("page.md")),
        "row 34: {error:?}"
    );
    assert_eq!(error.to_string(), "page.md has no code link on line 2");
    assert_eq!(
        read(tree.path(), "page.md"),
        UNRECORDED_PAGE,
        "row 34's page"
    );
}

#[test]
fn fix_tree_fixes_each_page() {
    let tree = code_tree();
    write(tree.path(), "a.md", FIXED_PAGE);
    write(tree.path(), "b.md", MOVED_PAGE);
    let actions = fix_tree(tree.path()).expect("fix succeeds");
    let expected = vec![Rewrite {
        file: "b.md".to_owned(),
        ..at(1, 1, "code.txt#L1-L3", moved("L2-L4"))
    }];
    assert_eq!(actions, expected);
    assert_eq!(
        read(tree.path(), "a.md"),
        FIXED_PAGE,
        "a.md, which was right"
    );
    assert_eq!(read(tree.path(), "b.md"), FIXED_PAGE, "b.md, which moved");
}

#[test]
fn a_page_given_twice_is_recorded_once() {
    // docs/spec.md, "How a link is rewritten": the second time, the page is as the first left it,
    // so its link's title is its record now.
    let tree = tree(UNRECORDED_PAGE);
    let targets = [page_target(None), page_target(None)].concat();
    let actions = record_files(tree.path(), &targets, &DEFAULTS).expect("record succeeds");
    let expected = vec![at(
        1,
        1,
        "code.txt#L2-L4",
        recorded("335f556c c273420e", Was::Unrecorded),
    )];
    assert_eq!(actions, expected);
    assert_eq!(read(tree.path(), "page.md"), RECORDED_PAGE);
}

#[test]
fn a_page_given_twice_is_listed_twice() {
    // docs/spec.md, "How a link is rewritten": a page given twice is read, rewritten and listed
    // twice. A link that is acted on and can't be rewritten is as it was the second time, so it
    // is listed again: a repeated target, or a repeated file, is not dropped.
    let reference = "[`waits`][w]\n\n[w]: code.txt#L2-L4\n";
    let tree = tree(reference);
    let targets = [page_target(None), page_target(None)].concat();
    let actions = record_files(tree.path(), &targets, &DEFAULTS).expect("record succeeds");
    let listed = not_written(at(
        1,
        1,
        "code.txt#L2-L4",
        recorded("335f556c c273420e", Was::Unrecorded),
    ));
    assert_eq!(actions, vec![listed.clone(), listed], "record");
    assert_eq!(read(tree.path(), "page.md"), reference, "record's page");

    let reference = "[`waits`][w]\n\n[w]: code.txt#L1-L3 \"335f556c c273420e\"\n";
    let tree = self::tree(reference);
    let files = [page_md(), page_md()].concat();
    let actions = fix_files(tree.path(), &files).expect("fix succeeds");
    let listed = not_written(at(1, 1, "code.txt#L1-L3", moved("L2-L4")));
    assert_eq!(actions, vec![listed.clone(), listed], "fix");
    assert_eq!(read(tree.path(), "page.md"), reference, "fix's page");
}

#[test]
fn two_lines_of_a_page_are_two_targets() {
    // Listed in the targets' order, not the page's.
    let tree = tree(THREE_LINES);
    let targets = [page_target(Some(3)), page_target(Some(1))].concat();
    let actions = record_files(tree.path(), &targets, &DEFAULTS).expect("record succeeds");
    let expected: Vec<Rewrite> = [3, 1]
        .into_iter()
        .map(|line| {
            at(
                line,
                1,
                "code.txt#L2-L4",
                recorded("335f556c c273420e", Was::Unrecorded),
            )
        })
        .collect();
    assert_eq!(actions, expected);
    assert_eq!(
        read(tree.path(), "page.md"),
        "[`waits`](code.txt#L2-L4 \"335f556c c273420e\")\n\
         [`waits`](code.txt#L2-L4)\n\
         [`waits`](code.txt#L2-L4 \"335f556c c273420e\")\n"
    );
}

#[test]
fn a_line_with_no_link_writes_no_page() {
    // docs/spec.md, "Record": every target's page is read, and its line looked for, before any
    // page is written, so `a.md`, the first target, is not recorded.
    let tree = code_tree();
    write(tree.path(), "a.md", UNRECORDED_PAGE);
    write(tree.path(), "b.md", UNRECORDED_PAGE);
    let targets = [
        RecordTarget {
            file: PathBuf::from("a.md"),
            line: None,
        },
        RecordTarget {
            file: PathBuf::from("b.md"),
            line: Some(9),
        },
    ];
    let error = record_files(tree.path(), &targets, &DEFAULTS).expect_err("b.md has no line 9");
    assert!(
        matches!(&error, Error::NoLinkOnLine { path, line: 9 } if path == Path::new("b.md")),
        "{error:?}"
    );
    assert_eq!(read(tree.path(), "a.md"), UNRECORDED_PAGE, "a.md");
    assert_eq!(read(tree.path(), "b.md"), UNRECORDED_PAGE, "b.md");
}

#[test]
fn a_page_that_cannot_be_read_writes_no_page() {
    // docs/spec.md, "Record": a page that can't be read is found, as a line with no link is,
    // before any page is written.
    let tree = code_tree();
    write(tree.path(), "a.md", UNRECORDED_PAGE);
    let targets = [
        RecordTarget {
            file: PathBuf::from("a.md"),
            line: None,
        },
        RecordTarget {
            file: PathBuf::from("b.md"),
            line: None,
        },
    ];
    let error = record_files(tree.path(), &targets, &DEFAULTS).expect_err("b.md is not there");
    assert!(
        matches!(&error, Error::Read { path, .. } if path == Path::new("b.md")),
        "{error:?}"
    );
    assert_eq!(read(tree.path(), "a.md"), UNRECORDED_PAGE, "a.md");
}

/// Makes the file at `path` read-only.
#[cfg(unix)]
fn make_read_only(path: &Path) {
    let mut permissions = std::fs::metadata(path)
        .expect("the file's metadata can be read")
        .permissions();
    permissions.set_readonly(true);
    std::fs::set_permissions(path, permissions).expect("the file can be made read-only");
}

#[cfg(unix)]
#[test]
fn a_page_that_cannot_be_written_is_an_error() {
    let tree = tree(UNRECORDED_PAGE);
    let page = tree.path().join("page.md");
    make_read_only(&page);
    // Where the tests run as root, as in a container, a read-only file can still be written, and
    // the error can't be raised. Writing the page's own bytes back to it finds that out, and the
    // test then returns.
    if std::fs::write(&page, UNRECORDED_PAGE).is_ok() {
        return;
    }
    let error =
        record_files(tree.path(), &page_target(None), &DEFAULTS).expect_err("page.md is read-only");
    assert!(
        matches!(&error, Error::Write { path, .. } if path == Path::new("page.md")),
        "{error:?}"
    );
    let text = error.to_string();
    assert!(
        text.starts_with("can't write page.md: "),
        "{text:?} starts with the path"
    );
    assert_eq!(read(tree.path(), "page.md"), UNRECORDED_PAGE);
}

#[cfg(unix)]
#[test]
fn a_page_fix_cannot_write_is_an_error() {
    // `fix_files`' doc: when a page can't be written, the pages before it stay rewritten.
    let tree = code_tree();
    write(tree.path(), "a.md", MOVED_PAGE);
    write(tree.path(), "b.md", MOVED_PAGE);
    let b = tree.path().join("b.md");
    make_read_only(&b);
    // As in `a_page_that_cannot_be_written_is_an_error`: where the tests run as root, a
    // read-only file can still be written, and the test returns.
    if std::fs::write(&b, MOVED_PAGE).is_ok() {
        return;
    }
    let files = [PathBuf::from("a.md"), PathBuf::from("b.md")];
    let error = fix_files(tree.path(), &files).expect_err("b.md is read-only");
    assert!(
        matches!(&error, Error::Write { path, .. } if path == Path::new("b.md")),
        "{error:?}"
    );
    assert_eq!(read(tree.path(), "a.md"), FIXED_PAGE, "a.md, fixed before");
    assert_eq!(read(tree.path(), "b.md"), MOVED_PAGE, "b.md");
}

#[cfg(unix)]
#[test]
fn a_linked_file_that_cannot_be_read_writes_no_page() {
    // docs/spec.md, "How a link is rewritten": every page is decided before any is written, so a
    // file that `b.md` links to and that can't be read leaves `a.md` as it was, for fix and for
    // record alike.
    use std::os::unix::fs::PermissionsExt;

    let tree = code_tree();
    let secret = tree.path().join("secret.txt");
    write(tree.path(), "secret.txt", "x\n");
    std::fs::set_permissions(&secret, std::fs::Permissions::from_mode(0o000))
        .expect("the file's mode can be set");
    // Where the tests run as root, a file of mode 000 can still be read, and the test returns.
    if std::fs::read(&secret).is_ok() {
        return;
    }
    let is_secret = |error: &Error| matches!(error, Error::Read { path, .. } if *path == secret);
    let files = [PathBuf::from("a.md"), PathBuf::from("b.md")];

    write(tree.path(), "a.md", MOVED_PAGE);
    write(tree.path(), "b.md", "[`x`](secret.txt#L1 \"335f556c\")\n");
    let error = fix_files(tree.path(), &files).expect_err("secret.txt can't be read");
    assert!(is_secret(&error), "fix: {error:?}");
    assert_eq!(read(tree.path(), "a.md"), MOVED_PAGE, "fix's a.md");

    write(tree.path(), "a.md", UNRECORDED_PAGE);
    write(tree.path(), "b.md", "[`x`](secret.txt#L1)\n");
    let targets: Vec<RecordTarget> = files
        .iter()
        .map(|file| RecordTarget {
            file: file.clone(),
            line: None,
        })
        .collect();
    let error = record_files(tree.path(), &targets, &DEFAULTS).expect_err("secret.txt");
    assert!(is_secret(&error), "record: {error:?}");
    assert_eq!(read(tree.path(), "a.md"), UNRECORDED_PAGE, "record's a.md");
}

#[test]
fn two_paths_of_one_page_are_one_page() {
    // docs/spec.md, "How a link is rewritten": `page.md` and `./page.md` name one file, so the
    // second target is decided on the text the first left, and the first's edit is kept.
    let tree = tree(THREE_LINES);
    let targets = [
        RecordTarget {
            file: PathBuf::from("page.md"),
            line: Some(1),
        },
        RecordTarget {
            file: PathBuf::from("./page.md"),
            line: Some(3),
        },
    ];
    let actions = record_files(tree.path(), &targets, &DEFAULTS).expect("record succeeds");
    let action = recorded("335f556c c273420e", Was::Unrecorded);
    let expected = vec![
        at(1, 1, "code.txt#L2-L4", action.clone()),
        Rewrite {
            file: "./page.md".to_owned(),
            ..at(3, 1, "code.txt#L2-L4", action)
        },
    ];
    assert_eq!(actions, expected, "record");
    assert_eq!(
        read(tree.path(), "page.md"),
        "[`waits`](code.txt#L2-L4 \"335f556c c273420e\")\n\
         [`waits`](code.txt#L2-L4)\n\
         [`waits`](code.txt#L2-L4 \"335f556c c273420e\")\n",
        "record's page"
    );

    // Fix moves the link the first time, and finds it right the second.
    let tree = self::tree(MOVED_PAGE);
    let files = [PathBuf::from("page.md"), PathBuf::from("./page.md")];
    let actions = fix_files(tree.path(), &files).expect("fix succeeds");
    assert_eq!(
        actions,
        vec![at(1, 1, "code.txt#L1-L3", moved("L2-L4"))],
        "fix"
    );
    assert_eq!(read(tree.path(), "page.md"), FIXED_PAGE, "fix's page");
}

#[cfg(unix)]
#[test]
fn two_hard_links_of_one_page_are_one_page() {
    // docs/spec.md, "How a link is rewritten": a hard link names the same file as the page, under
    // a path that no symbolic link resolves to, so the second target is still decided on the
    // text the first left, and the first's edit is kept.
    let tree = tree(THREE_LINES);
    std::fs::hard_link(tree.path().join("page.md"), tree.path().join("link.md"))
        .expect("the hard link is made");
    let targets = [
        RecordTarget {
            file: PathBuf::from("page.md"),
            line: Some(1),
        },
        RecordTarget {
            file: PathBuf::from("link.md"),
            line: Some(3),
        },
    ];
    let actions = record_files(tree.path(), &targets, &DEFAULTS).expect("record succeeds");
    let action = recorded("335f556c c273420e", Was::Unrecorded);
    let expected = vec![
        at(1, 1, "code.txt#L2-L4", action.clone()),
        Rewrite {
            file: "link.md".to_owned(),
            ..at(3, 1, "code.txt#L2-L4", action)
        },
    ];
    assert_eq!(actions, expected);
    let both_recorded = "[`waits`](code.txt#L2-L4 \"335f556c c273420e\")\n\
                         [`waits`](code.txt#L2-L4)\n\
                         [`waits`](code.txt#L2-L4 \"335f556c c273420e\")\n";
    assert_eq!(read(tree.path(), "page.md"), both_recorded);
    assert_eq!(read(tree.path(), "link.md"), both_recorded);
}

#[test]
fn an_unchanged_page_is_not_written() {
    // Row 10's page is right, so fix keeps no edit and does not write it. On Unix the page is
    // read-only, so that a write of it would be an error; where the tests run as root, that write
    // would succeed, and the comparison of the bytes is what is left of the test.
    let tree = tree(FIXED_PAGE);
    #[cfg(unix)]
    make_read_only(&tree.path().join("page.md"));
    let actions = fix_files(tree.path(), &page_md()).expect("fix succeeds");
    assert_eq!(actions, Vec::new());
    assert_eq!(read(tree.path(), "page.md"), FIXED_PAGE);

    // Row 11's page has a link that fix acts on and can't rewrite: no edit is kept, so the page
    // is not written either.
    let reference = "[`waits`][w]\n\n[w]: code.txt#L1-L3 \"335f556c c273420e\"\n";
    let tree = self::tree(reference);
    #[cfg(unix)]
    make_read_only(&tree.path().join("page.md"));
    let actions = fix_files(tree.path(), &page_md()).expect("fix succeeds");
    let expected = vec![not_written(at(1, 1, "code.txt#L1-L3", moved("L2-L4")))];
    assert_eq!(actions, expected);
    assert_eq!(read(tree.path(), "page.md"), reference);
}

#[test]
fn the_display_of_a_rewrite() {
    // docs/spec.md, "Running it": the line listed for each link an operation acted on.
    let rewrite = |action: Action, written: bool| Rewrite {
        file: "docs/dev/table.md".to_owned(),
        line: 40,
        column: 3,
        destination: "../../src/table.rs#L239-L254".to_owned(),
        action,
        written,
    };
    let record = "335f556c c273420e";
    let cases = [
        (rewrite(moved("L241-L256"), true), "moved to #L241-L256"),
        (
            rewrite(moved_changed("L241-L256"), true),
            "moved to #L241-L256, changed",
        ),
        (
            rewrite(recorded(record, Was::Unrecorded), true),
            "recorded \"335f556c c273420e\"",
        ),
        (
            rewrite(recorded(record, Was::Changed), true),
            "recorded \"335f556c c273420e\", was changed",
        ),
        (
            rewrite(recorded(record, Was::Drifted), true),
            "recorded \"335f556c c273420e\", was drifted",
        ),
        (
            rewrite(moved("L241-L256"), false),
            "not rewritten; it moved to #L241-L256",
        ),
        (
            rewrite(moved_changed("L241-L256"), false),
            "not rewritten; it moved to #L241-L256, changed",
        ),
        (
            rewrite(recorded(record, Was::Unrecorded), false),
            "not rewritten; its record is \"335f556c c273420e\"",
        ),
        // A title that is not rewritten is listed without what the link was.
        (
            rewrite(recorded(record, Was::Changed), false),
            "not rewritten; its record is \"335f556c c273420e\"",
        ),
    ];
    for (rewrite, action) in cases {
        let expected =
            format!("docs/dev/table.md:40:3: link to ../../src/table.rs#L239-L254: {action}");
        assert_eq!(rewrite.to_string(), expected, "{rewrite:?}");
    }
}
