# CLAUDE.md

`doclinks` checks that links from Markdown pages to lines of code still point at the lines they were written for.
It is one crate: a library, `doclinks::...`, and the command `doclinks`.

- `src/lib.rs`: the public types and their text.
- `src/link.rs`: Markdown to code links, and the rules that read a link alone.
- `src/check.rs`: one link against the file system, and the functions that check files and trees.
- `src/record.rs`: the hash, a record's form, and a link's candidates.
- `src/settings.rs`: the settings and `doclinks.toml`.
- `src/rewrite.rs`: `--fix` and `--record`, which rewrite links in pages.
- `src/walk.rs`: finding the Markdown files under a root.
- `src/main.rs`: the command.
- `docs/spec.md`: what the check does, exactly.
  Tests are written from it, not from the code.

## Commands

Run from the repository's top.

- Build: `cargo build`
- Test: `cargo test` (unit tests, `tests/` integration tests, and doc tests)
- Format: `cargo fmt --all`
- Lint: `cargo clippy --all-targets --all-features -- -D warnings`
- Docs: `RUSTDOCFLAGS="-D warnings" cargo doc --no-deps`
- Markdown: `rumdl check .` to lint, `rumdl fmt .` to fix (rumdl 0.3.0: `cargo install rumdl@0.3.0 --locked`)
- The check, on this repository: `cargo run -q`

## Conventions

- Edition 2024, MSRV 1.99; raise it freely.
- Lints, in `Cargo.toml`: clippy `all` + `pedantic` warn, `unsafe_code` denied, `missing_docs` warn, so every public item needs a `///` doc comment.
- Safe code only: nothing here needs `unsafe`.
- Markdown has one sentence per line, with no length limit (`.rumdl.toml`).
  Rust doc comments are wrapped at 100 columns.
- Text files have `\n` line endings on every platform (`.gitattributes`), since tests read files of the repository and assert positions.
- CI (`.github/workflows/ci.yml`) runs fmt, clippy, test, doc and the Markdown check with warnings as errors, builds on the MSRV, and lints the build for Windows; keep all five clean on every commit that reaches a feature branch or `main`.
- A code comment cites a page by its path and a section's name, as in `docs/spec.md, "Running it"`.
- Readable code comes first: nothing here is a hot path.

## Project tracking

- `docs/project/roadmap.md`: planned and proposed tasks.
  Move a finished task to `docs/project/changelog.md` in the same commit as the work.
- `docs/project/decisions.md`: choices with significant alternatives, newest first.
- `.claude/plans/`: plans, one directory each, laid out and edited as `docs/dev/workflow.md`, "Plans", says.
  A plan's `design.md` gives exact trait and function signatures, type definitions, and error types with each variant's condition and message.

## Workflow and testing

Follow `docs/dev/workflow.md` unless specifically asked to omit part of it.
What is particular to this repository:

- Unit tests are inline with the module; integration tests and golden files are in `tests/` (`docs/dev/testing.md`).
- A stub's body is `todo!()`.
- The checks a piece must pass are CI's five, without warning.
- The mutation tool is `cargo mutants` (`docs/dev/testing.md`, "Mutation testing").
- A released tag is never moved: a fix is a new version.

## Code reviews

When asked to review implementation or test code, unless explicitly asked not to:

- Check the plan, if there is one, for notes on the implementation.
- Verify that the implementation matches `docs/spec.md` and the plan, and say whether the specification was the right way to solve the problem, now that the code can be seen.
- Look for every bug.
- Check the page against the code and assume neither is right.
- For each issue, suggest at least one fix; with more than one, say which and why.
