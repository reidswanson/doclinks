# Decisions

Status: **record**.

Choices where there were significant alternatives, newest first.
Each records what was decided and why, so it isn't reopened by accident.
Open work is in [roadmap.md](roadmap.md).

## 2026-11-30: A project's own test of its pages is skipped by name under cargo-mutants

- **Decided:** the README tells a project that runs cargo-mutants to pass `--skip` with its test's name in a `.cargo/mutants.toml`, and `doclinks` itself does nothing to tell that cargo-mutants runs it.
- **Why:** under cargo-mutants the test fails on any mutant that moves a linked line or edits a link's first line, which counts the mutant as caught and hides the gap in the tests it was there to find; cargo-mutants 27.1.0 sets no variable meant to say that it runs the tests, only [Insta](https://insta.rs)'s `INSTA_UPDATE` and `INSTA_FORCE_PASS`, and the skip in `.cargo/mutants.toml` turned a probe's false catch into a miss.
- **Alternatives:** a test that returns early when `INSTA_FORCE_PASS` is `0`, which is undocumented as a sign of cargo-mutants, may be set by anyone and dropped by any release, and would skip the test silently on a guess; marking the test `#[ignore]` and running it with `--include-ignored` in CI, which a plain `cargo test` would then leave out.
- **Costs:** the skip matches the test by its name, so a renamed test is checked under cargo-mutants again until the file is changed with it; each project must add the file itself; a project that passes its tests other arguments must put them in the file beside the skip, never on `cargo mutants`' command line, since a second `--` makes the skip a filter that runs this test alone; and the skip was tried under cargo-mutants' default, `cargo test`, and nothing else: under `test_tool = "nextest"` it is untried, and a test target with `harness = false` whose harness rejects `--skip` fails the baseline.

## 2026-11-29: The workflow and conventions pages are copies, kept the same in every project

- **Decided:** the two pages are copies of two pages the maintainer keeps for all of their projects; each is the same in every project that follows it, carries a stamp that names the version it was copied from, and is never edited here; what this repository adds is in its `CLAUDE.md`, and where it departs from a page is in `exceptions.md` beside the copies, which wins over the page.
  The repository gains the lint `undocumented_unsafe_blocks`, which the conventions page asks for; nothing here has `unsafe`, so nothing else changes.
  The British spellings of `README.md` and `docs/README.md` are corrected, since the conventions page asks for American English.
  The workflow copy adds these rules to the page it replaces: a decision is a strong preference, which a session that finds a clearly better solution reports and never departs from on its own; a plan's `README.md` has the table of pieces, and each review a title of a fixed form; a fault that a review finds gets a failing test before its fix; a piece with no code is Implemented once it is written and Reviewed once its review is revised; and a plan of one file holds its reviews as a plan under its "Reviews".
  The conventions page is new here as a whole, with its rules for American English, for algorithm pages and for links to code.
- **Why:** the pages were copied by hand between projects and had drifted; a copy in each repository still documents how it was built, which a page kept outside it would not.
- **Alternatives:** keeping a page of this repository's own, which is what drifted; citing one page kept outside the repository, which a clone of this repository alone would not have.
- **Costs:** a rule is changed at the source and arrives here as a commit of the copy; the pages hold sections that apply to other projects, such as the one for a language this repository does not use; and a rule of this repository's own that contradicts a page is an entry of `exceptions.md`, not an edit.

## 2026-11-28: A line is taken only by a link that stands on it

- **Decided:** fix is kept off a line by another link that starts there only when that link has no record, or has one whose first hash is the line's.
  A link that starts there and is off its record takes no line.
  It supersedes the entry "Fix takes the candidate whose lines are the recorded ones" where that says a line is taken by any link that starts on it.
- **Why:** a link that is off its record has moved too, or is a problem the check reports, so it says nothing of whose line it is on.
  Taken by any link, code that moved down by the distance between two linked lines left the upper link where it was: of three links to three lines in a row, with one line put above them, each run of `--fix` moved one, and two items that changed places were never moved.
  A link that stands on its record, or has none to be off, still keeps another off its line, which is what tells two items with one first line apart.
- **Costs:** a link whose line was edited where it stands, so that it has drifted with no candidate, no longer keeps another link off that line; that needs the line to have been edited into the other link's recorded text.
- **Alternatives:** the command running fix until a pass moves nothing, which leaves the library as it was and lists positions from several readings of a page; saying in the specification that `--fix` is run again, which changes no code.

## 2026-11-28: Recorded lines that stand whole elsewhere are a problem

- **Decided:** a link whose first line holds the recorded text, whose lines are not the recorded ones, and whose recorded lines stand whole at another place fails the check, with the line they are at; fix still does not move it, and record takes the lines it is on.
  It supersedes the entry "A drift is a problem, and a change is a note" for such a link, which was a note, and the clause of "Fix takes the candidate whose lines are the recorded ones" that the check's note names the line.
- **Why:** two items with the same first line are the case records were made for, and code that moves down by the distance between them leaves the second's link on the first's lines with its first hash still right.
  As a note that passed the check, and after `--fix` both links pointed at the same lines.
  The tool knows both that the lines are not the recorded ones and that the recorded ones are whole elsewhere, which is as sure a sign of a move as a drift's one candidate.
- **Costs:** lines copied on purpose, with the original then edited, fail the commit until the link is recorded by its line; a changed link's line no longer has a hint, and `Changed` no field for one.
- **Alternatives:** a note, as before, which only `--strict` fails; fix moving the link to its one exact candidate, which repairs the move with no hand and puts a link on a copy made on purpose, where it reads as a checked link.

## 2026-11-28: Every page is decided before any is written, and a page is known by its file

- **Decided:** fix and record decide every page, with its edits made in memory, before any page is written, and then write each edited page once.
  Two paths are one page when they name the same file: on Unix by its device and inode, elsewhere by the path `std::fs::canonicalize` gives.
- **Why:** a linked file that could not be read, met on a later page, left the earlier pages rewritten and unlisted; decided first, an error of reading leaves every page as it was.
  A page given again is then no longer read back from disk, so `./a.md` after `a.md`, or a hard link of it, must be known as the page already edited, or its write would lose the first's edits.
- **Costs:** every page of a run is held in memory; a page that can't be written still leaves the pages before it rewritten and unlisted; off Unix two hard links of one file are two pages, and the last one written keeps only its own edits.
- **Alternatives:** returning the list of rewrites with the error, which changes the functions' signatures and leaves the pages half written; `same_file::Handle`, which knows a file on Windows too, and holds each page open, one descriptor for each page of a tree.

## 2026-11-27: An edit to a page is checked by reading the page again

- **Decided:** each edit is kept only if the page then gives the same links, with the one change meant.
- **Why:** a link's source can be written in ways the edit does not foresee, with escapes, character references or an empty title; reading the result is one rule that covers all of them, and the worst case is a link left as it was.
- **Costs:** a page is parsed once for each edit.
- **Alternatives:** a parser of link sources of our own, which would have to match the Markdown parser's in every corner.

## 2026-11-27: Fix takes the candidate whose lines are the recorded ones

- **Decided:** of the lines that hold a link's recorded first line, fix moves the link to the one whose range has the recorded hash, when there is exactly one; to the only candidate, when none is exact, and lists that move as changed; and nowhere otherwise.
  A link that is not rewritten is listed with the fragment or the record it should have.
  Fix makes no changed move, and no move of a link to one line, onto a line where another link of the page to the same file already starts, and it leaves a changed link whose recorded lines stand whole elsewhere, which the check's note names.
- **Why:** a first line such as `}` or `fn new() -> Self {` occurs more than once in a file, and with the name rule off most links start on such a line; the range's hash tells the occurrences apart.
  A move to lines that are not the recorded ones may be to another item, so it is marked where it is listed, and the check then notes the link as changed.
  A reference link is written by hand, and nothing else prints its record.
  `subexpectations` links two functions `top` of one file whose first lines are the same text: without the rule on a taken line, an edit to either signature would move its link onto the other.
  Recorded lines that stand whole elsewhere may be a copy made on purpose, so the link is noted and not moved.
  A link to one line has no range's hash, so each of its candidates is exact, and the rule on a taken line is the only thing that tells its item from another with the same first line.
- **Costs:** a link with one inexact candidate that no link of its page starts on is still moved, and is wrong when the item's first line was edited and another item has the old one; the mark and the changed note are what show it.
  A link to one line in the same case is moved with no mark and no note, since its one hash then matches.
  A page half fixed by hand, with one of two links to the same line already moved, keeps the other where it is; two spellings of one path, as `a.rs` and `./a.rs`, are not seen as one file.
- **Alternatives:** the first line alone, which refuses every repeated line and marks no move; moving only to an exact candidate, which refuses a link whose code moved and was edited, the usual case after real work.

## 2026-11-27: `--record` takes a page or a line of one, and refuses a link that moved

- **Decided:** `--record` needs a file; it records every link of the page that can be, or, given `page.md:<line>`, the links that start on that line, and it leaves a link whose recorded text is on another line; it takes a record of the other form as no record, lists what each link was, and finds a line with no link in any target before it writes a page.
- **Why:** a page is what a review rereads, so it is the unit recorded there; recording everything at once is the reflex to avoid.
  A line is for the edit of an item's first line, which fails the check at once: recording the page for it would clear the page's other changed links unread, in the middle of ordinary work.
  A link that moved must be put on its lines first, or the record would be of the wrong ones.
  A fragment edited from a line to a range leaves a title of the other form, which is no reason to make the writer delete it.
  The listing says which links were drifted, since those are the ones that may now be on other code; a mistyped line is the likeliest mistake, and it should not leave pages rewritten and unlisted.
- **Costs:** a page whose name ends in `:` and digits can't be recorded whole; the line is the link's, which the report prints, and not the code's; a link that record refuses and that is right where it stands is recorded only by deleting its title first.
- **Alternatives:** pages only, which makes a signature's edit cost the page's notices; recording the whole tree; naming a link by its destination, which need not be unique in a page.

## 2026-11-27: The settings are a file of two keys

- **Decided:** `doclinks.toml` at the root, with `name` and `records`; the command has no option for either.
- **Why:** the command run by hand and the project's test must agree without anyone repeating options; `name = "off"` lets a project link into a function's body, as `subexpectations` does; `records = "optional"` is 0.1.0's check, for a project that is still recording.
- **Costs:** two dependencies, `toml` and `serde`.
- **Alternatives:** options on the command line only, which the test and the hand would each have to repeat; a parser of our own for two keys, which is more code to test than the dependency saves; carrying the nearest-item rule over as a third value of `name`, Rust only, for a drift the record already catches.

## 2026-11-27: The hash is FNV-1a over the text without its whitespace, in 32 bits

- **Decided:** as [the specification](../spec.md#the-record) says: the 32-bit FNV-1a hash of a text's UTF-8 bytes, with every whitespace character removed first, written as eight lower-case hexadecimal digits; a range's hash is that of its lines joined with nothing between them.
- **Why:** dropping whitespace makes a re-indent or a rewrap no change, in any language; FNV-1a is ten lines with no dependency, and nothing here needs a hash that resists an attacker; eight digits make a false candidate, and so a wrong fix, one in four thousand million a line.
- **Costs:** an edit that only joins or splits words, as `a b` to `ab`, is not seen; `rustfmt` adds a comma when it breaks a list over lines, which is a change.
- **Alternatives:** four digits, which a two-thousand-line file gives a false candidate three times in a hundred; SHA-256 cut short, a dependency for no gain; comparing token by token, which needs each language's lexer.

## 2026-11-27: A drift is a problem, and a change is a note

- **Decided:** a first line that lost its text fails the check; lines edited under a first line that kept its text are reported and fail only under `--strict`; and a link with a record is looked at for a drift before its name.
- **Why:** one failure for both would fail a commit on every edit inside a linked function, and recording would become a reflex.
  The reread belongs at a review, once; the drift is cheap to fix at once, and mostly by `--fix`.
  The drift comes before the name because the record knows the one line the text went to, where the name is on every line that calls the item; a line past the end names that line too.
- **Costs:** between reviews a page may describe code that has changed; an edit to an item's first line, its signature, fails the commit until the link is recorded again.
- **Alternatives:** failing on any change; never failing on a change, with nothing to run at a review.

## 2026-11-27: A link carries a record of what it pointed at

- **Decided:** a link's title holds the hash of its first line and, for a range, of its lines; the check compares them with the file.
- **Why:** a rule that reads only the code as it is can't tell a link that is right from one that landed on a line that passes.
  The name rule passes a link left on a doc comment that names the item; the nearest-item rule of `subexpectations` passes a drift inside the item.
  A record catches both, and a range's end, in any language.
  It supersedes two things of the entry of 2026-11-22: that the command never rewrites a page, and its alternative "a copy of the line's text in the link", which a hash makes short.
  A wrong guess no longer reads as a checked link, since fix moves a link only to the recorded text.
- **Costs:** the tool rewrites pages; a page's source carries the hashes, and GitHub shows them when a link is hovered over; a link can't have a title of its own.
  A record is hashes, so a changed note says that a link's lines differ and not how: the reader has the code as it is, and `git log -L` for what it was.
  A title belongs to the lines it was recorded on, so a link pointed elsewhere by hand must lose its title first.
- **Alternatives:**
  - A lock file beside the pages: nothing in the page, but entries must be matched to links across edits, pruned, and renamed with pages, and a re-recorded link shows in another file's diff.
  - Marker comments in the code: they survive moves, and clutter the code, and the pages still need line numbers for GitHub.
  - Git as the memory, mapping lines forward from the commit that last touched the link: no stored state, but it needs the whole history, which a shallow CI clone and the mutation tool's copies lack.
  - Parsing each language to find the item: it fixes the nearest-item rule's regular expression, not the drift inside an item.

## 2026-11-27: The check is a repository of its own, used by a pinned tag

- **Decided:** `doclinks` is a public repository holding one crate, a library and a command; a project depends on a tag of it, as a git dev-dependency or an installed command.
- **Why:** two projects had each written the check, with different rules; a public project's CI must be able to fetch it; a tag means a change reaches a project only when it moves the pin.
- **Costs:** a release is a step of its own; a project's first build fetches and builds the crate's dependencies.
- **Alternatives:** a crate inside `zimo-scorer`, run by other repositories by its sibling path, which tied them to the scorer's `main`; a repository of all the user's tools, which would have to be public as a whole and would version unrelated tools by one tag; crates.io, not needed yet.

## 2026-11-27: Work is planned in pieces, built test-first, and merged a plan at a time

- **Decided:** the repository follows [Workflow](../dev/workflow.md).
  - A plan is a directory outside git, with one file per piece, edited in place, and a dated log of what changed.
  - A piece's tests are specified and written before its code, against stubs, and the implementer may not change them.
  - Tests and implementation are each reviewed twice, by a lower-tier model and then by one of the user's choosing, every step in a session of its own, and a mutation run closes the piece.
  - Golden files carry the cases seen from outside, malformed ones included; property tests carry what holds on every input; unit tests are for what neither reaches.
  - A piece is committed step by step on its own branch and squashed into its plan's feature branch, which is merged into `main` with a merge commit when the plan is done.
- **Why:**
  - A plan whose corrections are appended after the text they correct grows long, and every session must read both and reconcile them.
  - Tests written after the code are written from it, and check what it does, not what it should do.
  - A reviewer who has read the author's reasoning tends to repeat it; a session that has not finds faults whatever the model's tier.
  - A branch merged as its step commits buries the plan's history among them.
- **Costs:** up to twelve sessions for a piece; a test written first is rewritten when the specification changes under it, so pieces must be small; a feature branch can drift from `main`; the step commits' history is lost at the squash.
- **Alternatives:**
  - Tests after the code.
  - One review by a frontier model only, which loses what a second, independent reading finds.
  - One plan file, kept in order by discipline alone.
  - Squashing each piece straight into `main`, which puts half a feature there.
  - Squashing a whole plan into one commit, which leaves nothing for `git bisect` to find.
  - Plans in git, which mixes working notes into the repository's history.

## 2026-11-22: A link is right when its first line holds the item it names, and the pages are read by a Markdown parser

Decided in `zimo-scorer`, where the check was first written, and moved here with it.

- **Decided:**
  1. **The pages are read by the CommonMark parser `pulldown-cmark`,** with the golden files run by `tryfn`.
  2. **The pages are found by a walk under the `.gitignore` files,** with no `.git` needed, and with every setting that would let the user's machine change the result turned off.
  3. **A link is right when the first line it points to holds the item it names, as a whole word.**
     The link's text is exactly one code span; the name is its text without one trailing `()`, and after the last `::`, but not split at `.`.
  4. **A fragment that starts with `L` or `l` and a digit, and is not `L<n>` or `L<n>-L<n>`, is a problem;** any other fragment, and a link with a scheme, a host, no fragment, or a Markdown page or nothing as its path, is left alone.
  5. **Tables and footnotes are read,** as GitHub reads them; no other extension of the parser is on.
  6. **A path is not decoded:** a path with a space is written in angle brackets.
  7. **A link gives at most one problem, the first in a fixed order,** and a name that is not on its line is reported with the three lines nearest it that hold the name, and a count of the rest.
  8. **A root that is not a directory, or holds no Markdown file, is an error,** and an error that is not a finding exits with status 2.
  9. **The summary line is always printed, and the command never rewrites a page.**
- **Why:**
  - A check that finds links by pattern would have to recognise code spans, code blocks, reference links and tables itself; the form's own example of a link sits in a code block.
  - `cargo mutants` copies the tree without `.git`, so a test that asked git for the files would fail in every copy; the walk also sees a new page before it is added to git.
  - Matching text works the same in every language.
    One code span gives one name, with no rule for which word of a sentence is meant.
    The part after the last `::` is what a definition's line holds; a `.` is kept so that `rows.len()` can name an expression inside a body.
  - Reporting the near forms, such as `#l3`, `#L3-5` and GitHub's `#L3C5`, keeps a mistyped line from being skipped in silence, and leaving every other fragment alone leaves the writer of an honest anchor a form that passes.
    A destination that starts with `//` names a host, and read as a path under the root it would be a missing file.
  - A table splits a cell at a `|`, which can leave no link, and turns a `\|` into `|` before the cell's code spans are read; without footnotes, a footnote's later paragraphs, indented under it, are a code block, though GitHub draws them and a link in one is live on the page.
  - One problem in a fixed order keeps a golden file's text from depending on which checks an implementation runs.
    The usual stale link is code that moved a few lines, so the nearest lines are the ones wanted.
  - A mistyped `--root` is a likely mistake, and an empty clean report would pass it; status 2 lets a caller's log tell a stale link from a command that could not run.
  - A run that prints nothing would not show that the pages were read.
    Moving a link to where its name went is a guess when the name occurs more than once, and a wrong guess reads as a checked link, so the hint lists lines and chooses none.
- **Costs:**
  - A line that moved and still holds the same name passes, as when code moves down one line under a doc comment that names its item.
  - The walk's settings are a list to keep, each closing a way for the result to depend on the machine.
  - The fragments `#3`, `#Table` and `#Lines` pass unread, and a path that GitHub would decode, such as one with `%20` or a query, is a missing file.
- **Alternatives:**
  - A script that finds links by pattern.
  - The files that `git ls-files` lists.
  - Resolving the name as Rust, which needs a compiler's view of the code and does not cover other languages; a copy of the line's text in the link, which is exact and makes every link long and every edit of the line a doc change; searching the whole range for the name, which lets the link's start drift within it.
  - Reading every fragment on a file that is not `.md` as a line, which reports `chart.html#times` and `rules.pdf#page=12`; or every fragment that starts with `L` or `l`, which reports `chart.html#legend` and `LICENSE#license`.
  - Percent-decoding the path and dropping a query, as GitHub does, which adds rules for links no page has.
  - The first three lines of the file that hold the name, which are rarely the ones wanted for a name on dozens of lines.
  - A `--fix` that rewrites the link.
