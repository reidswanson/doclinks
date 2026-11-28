# Decisions

Status: **record**.

Choices where there were significant alternatives, newest first.
Each records what was decided and why, so it isn't reopened by accident.
Open work is in [roadmap.md](roadmap.md).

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
