# Conventions

<!-- A copy of the shared page conventions.md at c08f53b89d61: never edit it here -->

Status: **built**.

The conventions of every repository that follows them, with [workflow.md](workflow.md) for how work is planned, tested, committed and merged.
This page is the same in every such repository.
The repository's `CLAUDE.md` adds what is its own, such as its checks and where its algorithm pages live.
Where this repository departs from the page, [exceptions.md](exceptions.md) says so, and it wins; everything it does not name applies as written.

## Every repository

### Text and Markdown

- Everything written in a repository is in American English: its docs, its comments, its messages and the names in its code.
  Text written before the repository followed this rule is corrected as it is touched: prose where it is edited, and a name in code only by renaming all of its uses at once, which an edit to one use does not ask for.
  A dated entry of the repository's records is history, and keeps its spelling.
- Markdown has one sentence per line, with no length limit, so a changed sentence is a changed line in a diff.
  `rumdl` 0.3.0 checks it: `.rumdl.toml` holds the rules, `rumdl check .` must pass, and `rumdl fmt .` fixes what it can.
  The section for the repository's language, below, says how `rumdl` is installed; a repository with neither language says so in its `CLAUDE.md`.
- Text files have `\n` line endings on every platform: `.gitattributes` has `* text=auto eol=lf`.

### Checks

- The repository's checks, which its `CLAUDE.md` lists, pass with warnings as errors on every commit that reaches a feature branch or `main`.
  The section for the repository's language, below, says what they are at least.
- Where the repository has CI (`.github/workflows/ci.yml`), CI runs them.

### Algorithm pages

Each significant algorithm a repository implements has a page of its own in its developer docs, written by the plan that adds the algorithm and named in its `design.md`.
An algorithm page has these:

- **The idea:** the page opens with prose on the algorithm's main idea and the insights that motivate how it works.
- **The steps:** a step-by-step guide follows, one part at a time: what the part does and how.
- **The code:** where the prose describes what the code does, it links to the lines that do it, as [Links to code](#links-to-code) says, and says how that code carries the idea out.
- **Names:** a well-known algorithm or data structure is named where it is used, with a link to its description: a Wikipedia article, or a primary source such as its paper or its author's site.
- **Examples:** small examples make an abstract or intricate idea concrete.
- **Diagrams:** a diagram shows a structure or a process wherever it helps the reader, of whatever kind fits.
  It need not be clearer than the prose: a diagram that reinforces the prose, or gives another way to think about the idea, earns its place too.
  Some examples, not a complete list: a graph for an adjacency list, a tree for nested text, a state machine, a flow of steps, a table's layout in memory, or a sequence of calls.
  A diagram is Mermaid, which GitHub draws and a diff can read, or a text drawing in a code block.

A review of an algorithm page checks the prose against the code and assumes neither is right: the code may be right and the prose wrong, the prose right and the code wrong, both wrong, or both right.
Each disagreement is a finding, which says which side is wrong and why.

### Links to code

A link from a page of the docs to lines of code names, in backticks as its text, an item on the first line it points to, as in ``[`decompose`](path/to/file.rs#L42)``, or `#L42-L51` for a range, so that a check can tell when the code has moved.

- Where the repository runs such a check, its `CLAUDE.md` names it.
- The commit that moves the code fixes the links to it, whatever its piece's files.
- A review still checks that each link points at the lines its prose describes, which no check can know.

### Workflow

Work is planned in pieces, built test-first, and merged a plan at a time: [workflow.md](workflow.md) has the rules.
In short: a feature branch per plan, a branch per piece with a commit per step, each finished piece squashed into the feature branch, and the feature branch merged into `main` with `git merge --no-ff`; a plan of one piece has no feature branch, and its piece branch is squashed into `main`.

## Rust repositories

- Edition 2024.
  The MSRV is the stable release when it was last raised, and the root `Cargo.toml` holds it (`rust-version`); raise it freely while nothing outside depends on the crates.
- In a workspace, shared package metadata and lints live in the root `Cargo.toml` (`[workspace.package]`, `[workspace.lints]`); each crate inherits them with `field.workspace = true` and `[lints] workspace = true`.
- Lints: clippy `all` + `pedantic` warn, `unsafe_code` denied, clippy `undocumented_unsafe_blocks` warn, `missing_docs` warn, so every public item needs a `///` doc comment.
- Safe code is a strong preference, not a rule.
  `unsafe` is used only where safe code was tried and measured to fall short, or where no safe way exists, as at some foreign-function boundaries.
  Each use has `#[expect(unsafe_code, reason = "…")]` on the smallest item that holds it, a `// SAFETY:` comment that says why each of its requirements holds, and an entry in the repository's decisions that records the need and the safe code it replaced.
- Rust doc comments are wrapped at 100 columns.
- The mutation tool is `cargo mutants`.
- `rumdl` is installed with `cargo install rumdl@0.3.0 --locked`.
- The checks are at least fmt, clippy, test, doc and the Markdown check.

## Python repositories

- Python 3.11 or later, and `pyproject.toml` holds the oldest version supported (`requires-python`).
- `uv` runs everything: the dev tools are in the `dev` group of `pyproject.toml`, and `uv.lock` is committed.
- `ruff` formats and lints, with lines of at most 100 columns.
- `ty` checks the types, pinned to an exact version in the dev dependencies.
  It does not report a missing type hint, so ruff's `ANN` rules are selected beside it.
  It is upgraded as a change of its own, never as part of other work.
  If it gives wrong results for a library the repository depends on, the repository may use another checker, and records why in its decisions.
- The tests are run by `pytest`, with `hypothesis` for property tests, and the mutation tool is `mutmut`.
  A warning raised in a test fails it: `pyproject.toml` has `filterwarnings = ["error"]` under `[tool.pytest.ini_options]`.
- `rumdl` is one of the dev tools, pinned to its exact version and run as `uv run rumdl`.
- The checks are at least format, lint, types, test and the Markdown check.
