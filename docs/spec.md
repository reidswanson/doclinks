# Links from docs to code

Status: **built**.

A page that explains code can link to the lines that do what it says.
Such a link goes stale when the code moves, and its prose goes stale when the code changes.
This page says how a link is written, what the command `doclinks` checks of it, and how the command repairs it.
The reasons are in [decisions](project/decisions.md#2026-11-27-a-link-carries-a-record-of-what-it-pointed-at).

A link carries a record of the text it pointed at when it was recorded.
A link whose first line no longer has that text has **drifted**, which is a problem; one whose first line is right and whose lines have been edited has **changed**, which is noted and fails only when asked.
When the recorded lines stand whole at another place, it is a problem too, since the link may be on another item's lines.

## The form

A code link is a Markdown link to lines of a file that is not a Markdown page.
Its destination is the file's path, then `#L` and a line number, or `#L` and the first line, `-L` and the last line, for a range.
Its text is one code span, naming an item on the first line it points to, unless [the settings](#the-settings) turn that rule off.

From a page in `docs/dev/`, a link to one line:

```markdown
[`waits`](../../src/table.rs#L239)
```

And a link to a range of lines:

```markdown
[`waits`](../../src/table.rs#L239-L254)
```

- A line number is one to nine ASCII digits, the first not `0`; lines are numbered from 1.
- A range may start and end on the same line, as in `#L8-L8`, and may not end before it starts.
- A path is relative to the page's directory, or, when it starts with one `/`, to the root the check runs on, a repository's top.
  It may go through `..`, and may name a file outside the root.
- A file's lines are split at `\n`; a `\r` before the `\n` is dropped, a last line without a `\n` counts, and an empty file has no lines.
  A byte order mark, U+FEFF, at the start of the file is dropped before it is split, so a file that holds only one has no lines.

The **name** is the code span's text, with one trailing `()` dropped, and then, if it holds `::`, only what follows the last `::`:

| The code span's text | The name |
|---|---|
| `Table::waits()` | `waits` |
| `rows.len()` | `rows.len` |
| `Table::` or `()` | none: the link names no item |

A line **holds** the name when the name occurs in it as a whole word.
A word character is `_`, or a character for which Rust's [`char::is_alphanumeric`](https://doc.rust-lang.org/std/primitive.char.html#method.is_alphanumeric) holds.
Where the name begins with a word character, the character before the occurrence, if there is one, must not be one; where it ends with a word character, the same holds of the character after it.
Every occurrence on the line is tried: in `const HONORS_MASK: u32 = Table::HONORS << 2;` the name `HONORS` is held, at its second occurrence.
The comparison is exact, case included.

### The record

The **hash** of a text is the 32-bit [FNV-1a](https://en.wikipedia.org/wiki/Fowler%E2%80%93Noll%E2%80%93Vo_hash_function) hash of its UTF-8 bytes, taken after every `char` for which Rust's [`char::is_whitespace`](https://doc.rust-lang.org/std/primitive.char.html#method.is_whitespace) holds is removed.
It starts from `0x811c9dc5`; for each byte, it is XORed with the byte and then multiplied by `0x01000193`, wrapping at 32 bits.
It is written as eight hexadecimal digits, in lower case, with leading zeros.

| Text | Hash |
|---|---|
| the empty text | `811c9dc5` |
| `a` | `e40c292c` |
| `foobar`, and `foo bar`, and `f\too\nbar` | `bf9cf968` |

- **A line's hash** is the hash of the line.
- **A range's hash** is the hash of its lines' texts, joined with nothing between them.

So a line's hash does not change when it is re-indented, and a range's does not change when its lines are re-indented or broken at other places.
The lines are those of [the form](#the-form): split at `\n`, a `\r` before it dropped, and a byte order mark at the file's start dropped first, so that an editor that adds or drops one does not change line 1's hash.

A code link's **title** is the title of the link as the Markdown parser gives it, the empty text when it has none.
A link **covers one line** when its range's first and last lines are the same, as `#L8` and `#L8-L8` both do.

- A link with an empty title has **no record**.
- A link that covers one line has a record when its title is eight lower-case hexadecimal digits: its **first hash**.
- Any other link has a record when its title is eight such digits, one space, and eight such digits: its first hash, then its **range hash**.
- Any other title is not a record, and is problem 5 of [the problems](#the-problems).

A title is a **record of the other form** when the link covers one line and the title is two hashes with one space between them, or the link does not and the title is one hash; its first hash is the first of them.
It is not a record, and is problem 5: it is what a link is left with when its fragment is edited from a line to a range, or back, and only record reads it ([Record](#record)).

A link's **record now** is the record its lines would give: the hash of its first line, and, when it does not cover one line, a space and the hash of its range.
It is defined only when every line of the link is in the file.

From a page in `docs/dev/`, a link to a range, with its record:

```markdown
[`waits`](../../src/table.rs#L239-L254 "9c41e07a 1b22c3d4")
```

The two hashes here are for show, since the example's file is not one of this repository.

## What is checked

Markdown is read as GitHub reads it, with tables and footnotes, and only links are looked at.
An image is not a link, and nothing inside a code span, a code block or raw HTML is one.
A link inside an image's description is checked like any other, though GitHub draws the description as plain text.

### The links left alone

A link is not a code link, and is not checked, when it is an email autolink, such as `<ops@example.com>`, or when its destination:

- starts with a scheme, an ASCII letter followed by any ASCII letters, digits, `+`, `.` and `-`, and then `:`, as in `https:`, `mailto:` or `git+ssh:`;
- starts with `//`, which names a host;
- has no `#`;
- has a path, the part before its first `#`, that is empty or ends with `.md`, in lower case;
- has a fragment, the part after its first `#`, that does not start with `L` or `l` followed by an ASCII digit, as in `chart.html#times`, `chart.html#legend`, `rules.pdf#page=12` or `LICENSE#L`.

The destination is taken as the Markdown parser gives it: backslash escapes and character references are already undone, and angle brackets around it are gone.
A link's title is read too, as its record.

### The problems

A check is made under two [settings](#the-settings): the **name rule**, `first-line` or `off`, and **records**, `required` or `optional`.

Each code link gives at most one problem: the first of these that applies, in this order.

| # | Condition | Message |
|---|---|---|
| 1 | the fragment is not `L<n>` or `L<n>-L<n>`, as in `#l3`, `#L3-5`, `#L0` or `#L3C5` | `the fragment is not "#L<line>" or "#L<first>-L<last>"` |
| 2 | the range's last line is before its first | `the range ends before it starts` |
| 3 | the link's text is not exactly one code span; never with the name rule `off` | `the link's text is not one code span` |
| 4 | the name is empty; never with the name rule `off` | `the link's text names no item` |
| 5 | the title is not empty and is not a record of the link's form ([the record](#the-record)) | `the link's title is not its record` |
| 6 | the path names no regular file | `no such file` |
| 7 | the file is not UTF-8 | `the file is not UTF-8 text` |
| 8 | a line of the link is past the file's last line | `line {line} is past the last line ({count}){hint}` |
| 9 | the link has a record, and its first line's hash is not the record's first hash | `line {line} no longer holds the recorded text{hint}` |
| 10 | the first line of the link does not hold the name; never with the name rule `off` | `line {line} does not contain "{name}"{hint}` |
| 11 | the link has no record, and records are `required` | `the link has no record` |
| 12 | the link's range hash is not its range's hash, and the link has an exact candidate (below) | `lines {first}-{last} have changed since they were recorded{hint}` |

A drift is looked for before the name, so a link with a record that has moved off its item is reported with the one line its record knows, and not with every line that holds the name.
Row 10 is left for a link with no record, and for a first line that has the recorded text and not the name.

**The hint** of some lines, with a lead-in, says where those lines are:

| The lines | The hint |
|---|---|
| none | nothing |
| one | `; {lead-in} line {lines}` |
| two or three | `; {lead-in} lines {lines}` |
| more than three | `; {lead-in} lines {lines} and {n} more` |

`{lines}` is the three of those lines nearest to the link's first line, or all of them when there are fewer, in rising order and joined by `, `, and `{n}` is the number of the others.
Of two lines at the same distance from the link's first line, the lower is the nearer.
So the hint of lines 2 and 9, with the lead-in `the recorded text is on`, is `; the recorded text is on lines 2, 9`.

In 8, `{line}` is the first line when it is past the end, and the last line otherwise, and `{count}` is the file's number of lines.
`{hint}` is nothing unless the link has a record, and its first line is past the file's last line or has a hash that is not the record's first hash; then it is the hint of the link's candidates (below), with the lead-in `the recorded text is on`, as in `line 9 is past the last line (8); the recorded text is on line 2`.

In 9, `{line}` is the link's first line, and `{hint}` is the hint of the link's candidates, with the lead-in `it is on`.

In 10, `{line}` is the link's first line, `{name}` the name as it is, and `{hint}` is the hint of the lines of the file that hold the name, with the lead-in `it is on`.
So when the name is on lines 2, 3, 5 and 6 and the link points at line 4, the hint is `; it is on lines 2, 3, 5 and 1 more`.

A **candidate** of a link with a record is a line `c` of the file, other than the link's first line when that line is in the file, such that:

- the hash of line `c` is the record's first hash, and
- `c + (last - first)` is not past the file's last line, `first` and `last` being the link's.

So with candidates on lines 2 and 9 and the link on line 7, the message of 9 is `line 7 no longer holds the recorded text; it is on lines 2, 9`.

A candidate `c` is **exact** when the link covers one line, or when the hash of the lines `c` to `c + (last - first)` is the record's range hash.
The hints of rows 8 and 9 are made from every candidate, exact or not; [fix](#fix) tells them apart, and row 12 is given for an exact one alone.

In 12, `{first}` and `{last}` are the link's first and last lines, and `{hint}` is the hint of the link's exact candidates, with the lead-in `the recorded lines are at`, as in `lines 1-3 have changed since they were recorded; the recorded lines are at line 5`.
The link's first line holds the recorded text, or row 9 would apply, and its recorded lines stand whole at another place, so the link may now be on another item's lines, as when code moved down by the distance between two items with the same first line.
Fix does not move such a link, and record takes the lines it is on ([Fixing and recording](#fixing-and-recording)).

### Changed links

A link with no problem is **changed** when it has a range hash and its range's hash is not that hash.
It is not a problem.
Its message is `lines {first}-{last} have changed since they were recorded`, with the link's first and last lines.
A changed link has no exact candidate, since one would make it problem 12: its recorded lines stand whole nowhere, so they were edited where they are.

A link that covers one line is never changed: its only hash is its first line's, and a difference there is problem 9.

## The settings

The settings of a root are in the file `doclinks.toml` directly under it, in [TOML](https://toml.io/).

| Key | Values | Default | What it sets |
|---|---|---|---|
| `name` | `"first-line"`, `"off"` | `"first-line"` | the name rule |
| `records` | `"required"`, `"optional"` | `"required"` | whether a link with no record is problem 11 |

- When reading the file fails because nothing is there, or because a part of its path is not a directory (Rust's `std::io::ErrorKind::NotFound` or `NotADirectory`), there is no file, and every setting has its default.
- A key left out has its default; an empty file is a file with no key.
- Any other failure to read the file, text that is not UTF-8 or not TOML, a key other than these two, and a value other than those listed, is an error ([Running it](#running-it)).

With `name = "off"` a link's text is not looked at, so a link may point into the middle of a function, and only its record says whether it is still right.
With `records = "optional"` problem 11 is never given, so a link with an empty title is checked by the other rows alone.

## Which files

With no files named, the command checks every regular file under the root whose extension is `md`, in lower case, and that the `.gitignore` files under the root do not exclude.

- Hidden files and directories are checked, such as `.claude/README.md`.
- The `.gitignore` files apply whether or not the root has a `.git`; a `.gitignore` above the root, a `.ignore` file, `.git/info/exclude` and the user's own git settings are not read.
- A directory named `.git` is skipped with all it holds.
- A symbolic link is neither followed nor checked.

The files are checked sorted by their paths, compared as bytes.
When no file is named, a root that is not a directory is an error, and so is one that holds no such file.
When files are named, the root is not looked at itself, and a file under a root that is not a directory is one that can't be read.

## Running it

With the command installed ([README](../README.md#using-it)):

```sh
doclinks [--root <dir>] [--strict] [--fix | --record] [<file>...]
```

The command's own usage line, which `--help` prints:

```text
usage: doclinks [--root <dir>] [--strict] [--fix | --record] [<file>...]
```

- `--root <dir>`: the root; without it, the current directory.
- `<file>`: a Markdown file to check, instead of every file under the root.
  A file's path is relative to the root, not to the current directory, so `--root ../other docs/a.md` checks `../other/docs/a.md`; an absolute path names the file it names.
  A file named is checked whatever its extension, and a file named twice is checked and counted twice.
- `--strict`: a changed link makes the exit status 1.
- `--fix`: fix the links of the files, or of every Markdown file under the root when none is given ([Fix](#fix)); then check.
- `--record`: record the links of the files, of which there must be one at least ([Record](#record)); then check.
  Under `--record`, a file argument that ends with `:` and a line number, one to nine ASCII digits, the first not `0`, is a target with that line: the page is what stands before the `:`, so `docs/a.md:40` records the links that start on line 40 of `docs/a.md`.
  Any other file argument is a target with no line.
  The arguments are split once all are read, so `docs/a.md:40 --record` is the same; without `--record` no argument is split, and `docs/a.md:40` names a file.
  A page whose own name ends in that form can't be recorded whole.
- `--help` or `-h`, anywhere among the arguments: prints the usage line to standard output and exits 0, whatever else is given, even as the argument after `--root`.
- `--version` or `-V`, anywhere among the arguments: prints `doclinks` and the version of the package it was built from, as `doclinks 0.2.1`, to standard output and exits 0, whatever else is given but `--help` or `-h`, even as the argument after `--root`.

`--strict`, `--fix` and `--record` may each be given more than once, to no further effect.
The argument after `--root` is its value, whatever it starts with, so `--root -x` names the root `-x`.
Apart from `--help`, `-h`, `--version` and `-V`, the arguments are read left to right, and only the first usage error is reported.
That `--fix` and `--record` are both given is found on reading the second of the two; that `--record` has no file is found after every argument is read, so it is reported only when no other usage error is.

What the command does, in order, once its arguments are read:

1. It reads the settings of the root ([The settings](#the-settings)).
2. With `--fix` or `--record`, it runs the operation and prints a line for each link the operation acted on (below) to standard output.
3. It checks, the files named or every file under the root ([Which files](#which-files)), and prints the report.
   After `--record` the files checked are the targets' pages, each once, in the order they were first named, two being the same when their paths as given are equal.
4. It exits 0 when the report has no problem and, under `--strict`, no changed link; otherwise 1.

An error at any step prints its line (below) to standard error and exits 2; what the steps before it printed stays printed.

The report has a line for each problem, in the order of the files and then of the links in each; then a line for each changed link, in the same order; then a summary line:

```text
{file}:{line}:{column}: link to {destination}: {message}
files: {files}, code links: {links}, problems: {problems}, changed: {changed}
```

`{file}` is the page's path, with `/` between its parts on every platform: relative to the root when the command found it, and as it was given otherwise, so `./a.md` stays `./a.md`.
`{line}` and `{column}` are where the link's `[` is, both from 1, with the column counted in characters.
This `{line}` is a line of the page; the lines inside a message are lines of the linked file.
`{destination}` is the link's destination as the Markdown parser gives it (above).
`{message}` is the message of the problem's row in the table of [the problems](#the-problems), or a [changed link](#changed-links)'s message.
`{files}` is the number of pages read, `{links}` counts every code link, those with a problem included, `{problems}` is the number of problem lines, and `{changed}` is the number of changed links, which `{problems}` does not count.
Every line ends with `\n`.
For example:

```text
docs/dev/table.md:40:3: link to ../../src/table.rs#L239: line 239 does not contain "waits"; it is on line 241
files: 46, code links: 12, problems: 1, changed: 0
```

And a report with a drifted link and a changed one:

```text
docs/dev/table.md:40:3: link to ../../src/table.rs#L239-L254: line 239 no longer holds the recorded text; it is on line 241
docs/dev/table.md:52:1: link to ../../src/table.rs#L260-L271: lines 260-271 have changed since they were recorded
files: 46, code links: 12, problems: 1, changed: 1
```

Each link that fix or record acts on gives one line, in the order of the files and then of the links in each:

```text
{file}:{line}:{column}: link to {destination}: {action}
```

`{file}`, `{line}`, `{column}` and `{destination}` are the report's, read before the page was rewritten.

| The link was | `{action}` |
|---|---|
| given a new fragment | `moved to #{fragment}`, as in `moved to #L241-L256` |
| given a new fragment, the move changed | `moved to #{fragment}, changed` |
| given a new title | `recorded "{record}"`, as in `recorded "335f556c c273420e"`, with `, was changed` or `, was drifted` after it when the link was |
| to be given a new fragment, and not rewritten | `not rewritten; it moved to #{fragment}`, with `, changed` after it when the move is changed |
| to be given a new title, and not rewritten | `not rewritten; its record is "{record}"` |

The last two say what the writer must put there by hand, since nothing else prints a link's record.
A title that is not rewritten is listed without what the link was.
[Fixing and recording](#fixing-and-recording) says when a move is changed and what a link was.

The report goes to standard output, and the exit status says what it found:

| Status | When |
|---|---|
| 0 | the report has no problem and, under `--strict`, no changed link |
| 1 | the report has a problem, or, under `--strict`, a changed link |
| 2 | the command could not go on, with an error on standard error (below), the report not printed, and what was printed before the error left as it is |

Writing to a standard output that can't take it, such as a pipe closed early as in `doclinks | head -1`, panics with status 101, as most Rust commands do.

The lines on standard error for status 2:

| Cause | Line |
|---|---|
| `--root` is the last argument | `error: --root needs a directory`, then the usage line |
| `--root` is given twice | `error: --root is given twice`, then the usage line |
| any other argument starting with `-` | `error: unknown option {argument}`, then the usage line |
| `--fix` and `--record` are both given | `error: --fix and --record can't be given together`, then the usage line |
| `--record` is given, and no file | `error: --record needs a file`, then the usage line |
| the settings file is there and can't be used | `error: can't read the settings {path}: {message}` |
| the root is not a directory, with no file named | `error: {root} is not a directory` |
| the root holds no Markdown file, with no file named | `error: no Markdown files under {root}` |
| the walk of the root fails, with no file named | `error: can't list the Markdown files: {cause}` |
| a page, or a file it links to, can't be read | `error: can't read {path}: {cause}` |
| a page is not UTF-8 | `error: {path} is not UTF-8 text` |
| a target of `--record` names a line of its page that no code link starts on | `error: {path} has no code link on line {line}` |
| a page could not be written back | `error: can't write {path}: {cause}` |

`{argument}` is the argument as it was given.
`{root}` is the root as it was given.
`{path}` is a page's path as in `{file}`; for a file a link names, the path the check joined: the root, the page's directory and the link's path, as in `./docs/dev/../../src/table.rs` with the default root; and for the settings, the root joined with `doclinks.toml`, as in `./doclinks.toml` with the default root.
`{line}` is the line the target names.
`{message}` says in one line why the settings can't be used: the error the file system gave, the TOML parser's reason, as in ``unknown variant `none`, expected `first-line` or `off` ``, or `the file is not UTF-8 text`.
`{cause}` is the error that the walk or the file system gave.

This repository's own `cargo test` runs the same check on its pages, and a project that uses `doclinks` does the same with a test of its own ([README](../README.md#using-it)).

## Fixing and recording

Two operations rewrite links in pages: **fix**, which `--fix` runs, and **record**, which `--record` runs.
Each reads a page, decides for each code link in turn whether it **acts** on it, and writes the page back when any link was rewritten.
Each link it acts on is listed, as [Running it](#running-it) says.

### Fix

Fix acts on a link when all of these hold:

- rows 1, 2, 5, 6 and 7 of [the problems](#the-problems) do not apply, and the link has a record;
- the link's first line is past the file's last line, or its hash is not the record's first hash;
- the link has exactly one exact candidate, which is not **taken** when the link covers one line, or it has no exact candidate and exactly one candidate, which is not taken.

That candidate is `c`, and the move is **changed** when `c` is not exact.
A candidate `c` is **taken** when another code link of the page, one to which rows 1 and 2 of the problems do not apply, has a path that is the same text as the link's and `c` as its first line, and **stands** there: it has no record, or its record's first hash is the hash of line `c`.
A title that is not a record of its link's form is no record.
It is judged on the page as it was read, before any link of it is rewritten.
A link that starts on line `c` and is off its record there takes no line: its own code has moved, or it is a problem of its own, so links with records that moved together are all put back by one run, and two that changed places are both moved.
A move that is changed may be to another item's lines, and a link that already stands there says that it is.
So may the move of a link that covers one line: each of its candidates is exact, with no range's hash to tell one line from another that has the same text.
A move to an exact candidate of a link that does not cover one line is made whether its line is taken or not.
Fix rewrites the link's fragment to `L{c}` when the fragment has no `-`, and to `L{c}-L{c + (last - first)}` when it has.
The title is left as it is, so a link that moved with its lines intact is right again, and one whose move is changed is then a [changed link](#changed-links).

So of several lines that hold the first line's text, fix takes the one whose lines are the recorded ones, and takes none when two are or when none is.
It does not act on a link whose first line still holds the recorded text and whose last line is past the end: the file got shorter under the link, and no other line is a better place for it.
Nor does it act on a link of problem 12, whose first line holds the recorded text while its recorded lines stand whole elsewhere: the lines there may be a copy made on purpose, so the check names the line, and the writer moves the link there by hand or records the lines it is on.
A title belongs to the lines it was recorded on: a link whose fragment is pointed at other lines by hand, with its title left, has drifted, and fix moves it back to the recorded lines when they still stand.
So a link is pointed elsewhere by hand with its title deleted, and then recorded ([Record](#record)).
Fix reads no setting.

### Record

Record is given **targets**, each a page and, optionally, a line of it, as `--record` reads them from its file arguments ([Running it](#running-it)).
A link is **in** a target when the target has no line, or when the link's `[` is on that line of the page, counted as the report counts it.
Record first reads every target's page, in the order given, and a target with a line that has no code link on it is an error.
So that error, and a page that can't be read, is found before any page is written.
The first target, in the order given, that has either fault gives the error.

Record acts on a link in its target when all of these hold:

- the conditions of rows 1 to 4, 6 to 8 and 10 of [the problems](#the-problems) do not hold;
- one of these holds:
  - the title is empty;
  - the link has a record whose first hash is the first line's hash;
  - the link has a record and no candidate;
  - the title is a record of the other form ([the record](#the-record)) whose first hash is the first line's hash;
- its title is not its record now.

It rewrites the link's title to its record now.
What the link **was** is listed with it: **unrecorded** when its title was empty or a record of the other form, **changed** when it had a record with the first line's hash, and **drifted** otherwise.
It acts whatever the `records` setting is.
A link of problem 12 has a record with the first line's hash, so it is recorded where it stands, and listed as changed.
It does not act on a link whose record has not the first line's hash and that has a candidate: that link has moved, and fix or a hand must put it right first.
A link that record does not act on, and that is right where it stands, is recorded by deleting its title by hand and running record again.
That is the way out for an item's first line that was edited where it stands while its old text is on another line of the file, for a link pointed at other lines by hand, and for a title that is no record of either form.
A new link is written with no title, and recorded by its line.

### How a link is rewritten

Let `source` be the page's text from the link's first byte to its last, as the Markdown parser gives the link's range, and `needle` be `#` followed by the link's fragment.

A link is **not rewritten** when the operation acts on it and either:

- it is not an inline link, one whose destination is written in the link itself, as in `[text](destination "title")`: a reference link, whose destination is in a definition elsewhere in the page, is not one; or
- `needle` does not occur in `source`; or
- the edit is of a title that is not empty, and that title does not occur in `source` after the fragment, as when it is written with a character reference; or
- the edit below fails its check.

Otherwise, with `at` the byte where the last occurrence of `needle` in `source` starts:

- **A new fragment** replaces the bytes of the old one, which start at `at + 1`.
- **A new title, where there is none:** a space, `"`, the record and `"` are inserted after the fragment, and after the `>` that follows it if one does.
- **A new title, where there is one:** the record replaces the first occurrence of the old title in `source` after the fragment.

The edits of a page are made one at a time, from its last link to its first, so that none moves the bytes of one still to come.
Each edit is checked by reading the code links of the new text: there must be as many as before, the edited link must have the destination and the title the edit was to give it, and every other link must have the destination and title it had.
An edit that fails the check is undone, and its link is not rewritten.

Every page is decided, and its edits made, before any page is written; then each page with an edit kept is written, once, in the order the pages were first given.
So a page or a linked file that can't be read leaves every page as it was, and only a page that can't be written leaves the pages before it rewritten.
A page is written only when at least one edit was kept; every byte outside the edits is as it was, line endings included.
A page given twice, as two targets or as two files, is rewritten and listed twice, the second time as the first left it.
Two paths are the same page when they name the same file, so `a.md`, `./a.md` and a symbolic link to it are one page, and on Unix so is a hard link of it.
On other platforms two hard links of one file are two pages, and the last one written keeps only its own edits.
No edit adds or removes a line of the page, so a later target's line is the line it was.

### When to run each

- `doclinks`, in the tests and in CI: fails on a problem.
- `doclinks --fix`, after code has moved: puts each link that moved back on its lines.
- `doclinks --strict`, at a review: lists each link whose code changed, so that its prose is read again.
- `doclinks --record <page>`, once the page's prose is right: records what its links point at now.
- `doclinks --record <page>:<line>`, after an item's first line was edited where it stands: records the links that start on that line, a changed one among them, listed `, was changed`, and leaves the page's other changed links for the review.
- `doclinks --record <page>:<line>`, when a link's recorded lines stand whole elsewhere and the link is right where it stands, the other lines being a copy: records the lines it is on.
- `doclinks --record <page>:<line>`, after a link is written, or pointed at other lines by hand: a new link is written with no title, and a link pointed elsewhere has its old title deleted first.

## What it does not catch

- **A line that moved and still holds the same name.**
  The common case: code moves down one line, and the link is left on the line above the item, often the end of a doc comment that names it, such as ``/// `waits` gives the tiles that complete the hand.`` above `pub fn waits`.
  The check passes, and only a review that reads the link's line finds it.
  A record catches this: it is left only for a link with none, which `records = "optional"` allows.
- **A range whose last line is no longer the item's last,** as when the item grows or shrinks: the last line is checked only for being inside the file.
  A record catches this: it is left only for a link with none, which `records = "optional"` allows.
- **A link with no line,** such as a link to a whole file: there is nothing to check but that the file exists, which a Markdown linter such as `rumdl` checks.
- **A page that git tracks and a `.gitignore` excludes,** such as one added with `git add -f`: the command does not ask git which files it tracks, so it skips the page unless the page is named.
- **A reference link whose label has no definition,** such as ``[`Table`][tabel]`` with no `[tabel]:` line: the Markdown parser does not read it as a link.
- **A link recorded on the wrong lines.**
  `--record` records what a link points at, right or wrong; only a reader can say that the lines are the ones the prose means.
- **A link whose first line changed where it stands, while its code moved away,** with the name rule on and the name still on the old line, as on a doc comment: it is reported as drifted with no candidate, and `--record` would then record the old line.
- **Two different texts with one hash,** about one pair in four thousand million.
- **A link to one line that moved, where the old line now holds the same text,** as one `}` for another: the hash is the same, and nothing is reported.
  It is likeliest with the name rule off; a range in the same case is problem 12, which names the line its recorded lines are at.
- **A link to one line whose line was edited where it stands, while one other line of the file has the old text:** `--fix` moves it to that line, as if the code had moved, unless another link of the page already stands there.
  A link to a range is safer, since its lines tell the two places apart.
- **An edit to whitespace alone,** which the hash does not see.
  In most languages it changes nothing; in Python an indent can change what the code does.

## What it reports wrongly

A path is looked up as it is written, where GitHub would decode it.
So `my%20file.rs#L3` and `a.rs?plain=1#L3` are each `no such file`.
A path with a space is written in angle brackets, as in ``[`Table`](<my dir/a.rs#L3>)``, and a query is left off.
