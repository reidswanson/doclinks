# Links from docs to code

Status: **built**.

A page that explains code can link to the lines that do what it says.
This page says how such a link is written, and what the command `doclinks` checks of it.
The reasons are in [decisions](project/decisions.md).

## The form

A code link is a Markdown link to lines of a file that is not a Markdown page.
Its destination is the file's path, then `#L` and a line number, or `#L` and the first line, `-L` and the last line, for a range.
Its text is one code span, naming an item on the first line it points to.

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

### The problems

Each code link gives at most one problem: the first of these that applies, in this order.

| # | Condition | Message |
|---|---|---|
| 1 | the fragment is not `L<n>` or `L<n>-L<n>`, as in `#l3`, `#L3-5`, `#L0` or `#L3C5` | `the fragment is not "#L<line>" or "#L<first>-L<last>"` |
| 2 | the range's last line is before its first | `the range ends before it starts` |
| 3 | the link's text is not exactly one code span | `the link's text is not one code span` |
| 4 | the name is empty | `the link's text names no item` |
| 5 | the path names no regular file | `no such file` |
| 6 | the file is not UTF-8 | `the file is not UTF-8 text` |
| 7 | a line of the link is past the file's last line | `line {line} is past the last line ({count})` |
| 8 | the first line of the link does not hold the name | `line {line} does not contain "{name}"{hint}` |

In 7, `{line}` is the first line when it is past the end, and the last line otherwise, and `{count}` is the file's number of lines.
In 8, `{line}` is the link's first line, `{name}` the name as it is, and `{hint}` says which lines of the file do hold the name:

| The name is held by | `{hint}` |
|---|---|
| no line | nothing |
| one line | `; it is on line {lines}` |
| two or three lines | `; it is on lines {lines}` |
| more than three lines | `; it is on lines {lines} and {n} more` |

`{lines}` is the three of those lines nearest to the link's, or all of them when there are fewer, in rising order and joined by `, `, and `{n}` is the number of the others.
Of two lines at the same distance from the link's, the lower is the nearer.
So when the name is on lines 2, 3, 5 and 6 and the link points at line 4, the hint is `; it is on lines 2, 3, 5 and 1 more`.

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
doclinks [--root <dir>] [<file>...]
```

The command's own usage line, which `--help` prints:

```text
usage: doclinks [--root <dir>] [<file>...]
```

- `--root <dir>`: the root; without it, the current directory.
- `<file>`: a Markdown file to check, instead of every file under the root.
  A file's path is relative to the root, not to the current directory, so `--root ../other docs/a.md` checks `../other/docs/a.md`; an absolute path names the file it names.
  A file named is checked whatever its extension, and a file named twice is checked and counted twice.
- `--help` or `-h`, anywhere among the arguments: prints the usage line to standard output and exits 0, whatever else is given, even as the argument after `--root`.

The argument after `--root` is its value, whatever it starts with, so `--root -x` names the root `-x`.
Apart from `--help` and `-h`, the arguments are read left to right, and only the first usage error is reported.

The report has a line for each problem, in the order of the files and then of the links in each, and a summary line last:

```text
{file}:{line}:{column}: link to {destination}: {message}
files: {files}, code links: {links}, problems: {problems}
```

`{file}` is the page's path, with `/` between its parts on every platform: relative to the root when the command found it, and as it was given otherwise, so `./a.md` stays `./a.md`.
`{line}` and `{column}` are where the link's `[` is, both from 1, with the column counted in characters.
This `{line}` is a line of the page; the `{line}` inside a message is a line of the linked file.
`{destination}` is the link's destination as the Markdown parser gives it (above).
`{message}` is the message of the problem's row in the table of [the problems](#the-problems).
`{files}` is the number of pages read, `{links}` counts every code link, those with a problem included, and `{problems}` is the number of problem lines.
For example:

```text
docs/dev/table.md:40:3: link to ../../src/table.rs#L239: line 239 does not contain "waits"; it is on line 241
files: 46, code links: 12, problems: 1
```

The report goes to standard output, and the exit status says what it found:

| Status | When |
|---|---|
| 0 | the report has no problem |
| 1 | the report has a problem |
| 2 | the check could not be made, with the report not printed and an error on standard error (below) |

Writing to a standard output that can't take it, such as a pipe closed early as in `doclinks | head -1`, panics with status 101, as most Rust commands do.

The lines on standard error for status 2:

| Cause | Line |
|---|---|
| `--root` is the last argument | `error: --root needs a directory`, then the usage line |
| `--root` is given twice | `error: --root is given twice`, then the usage line |
| any other argument starting with `-` | `error: unknown option {argument}`, then the usage line |
| the root is not a directory, with no file named | `error: {root} is not a directory` |
| the root holds no Markdown file, with no file named | `error: no Markdown files under {root}` |
| the walk of the root fails, with no file named | `error: can't list the Markdown files: {cause}` |
| a page, or a file it links to, can't be read | `error: can't read {path}: {cause}` |
| a page is not UTF-8 | `error: {path} is not UTF-8 text` |

`{argument}` is the argument as it was given.
`{root}` is the root as it was given.
`{path}` is a page's path as in `{file}`, or, for a file a link names, the path the check joined: the root, the page's directory and the link's path, as in `./docs/dev/../../src/table.rs` with the default root.
`{cause}` is the error that the walk or the file system gave.

This repository's own `cargo test` runs the same check on its pages, and a project that uses `doclinks` does the same with a test of its own ([README](../README.md#using-it)).

## What it does not catch

- **A line that moved and still holds the same name.**
  The common case: code moves down one line, and the link is left on the line above the item, often the end of a doc comment that names it, such as ``/// `waits` gives the tiles that complete the hand.`` above `pub fn waits`.
  The check passes, and only a review that reads the link's line finds it.
- **A range whose last line is no longer the item's last,** as when the item grows or shrinks: the last line is checked only for being inside the file.
- **A link with no line,** such as a link to a whole file: there is nothing to check but that the file exists, which `rumdl` does.
- **A page that git tracks and a `.gitignore` excludes,** such as one added with `git add -f`: the command does not ask git which files it tracks, so it skips the page unless the page is named.
- **A reference link whose label has no definition,** such as ``[`Table`][tabel]`` with no `[tabel]:` line: the Markdown parser does not read it as a link.

## What it reports wrongly

A path is looked up as it is written, where GitHub would decode it.
So `my%20file.rs#L3` and `a.rs?plain=1#L3` are each `no such file`.
A path with a space is written in angle brackets, as in ``[`Table`](<my dir/a.rs#L3>)``, and a query is left off.
