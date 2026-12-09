# Roadmap

Status: **record**.

Planned work is agreed, in rough order.
Proposed work is not yet agreed.
A finished task moves to [changelog.md](changelog.md) in the same commit as the work.

## Planned

- **The help names the version,** as [Command-line tools](../dev/conventions.md#command-line-tools) asks: what `--help` and `-h` print gives the version as well as the usage line; the rest of the rule the command already follows.
- **The checks run locally, and CI only while the repository is public** ([Conventions](../dev/conventions.md#checks)): a `scripts/check` that runs every check of `CLAUDE.md` and of CI, in the form of the conventions page; a `hooks = ".githooks"` key in `dev-workflow`'s `consumers.toml`, then `uv run sync.py apply doclinks` there, and `git config core.hooksPath .githooks` here; CI, where there is one, as one job that runs `scripts/check`; and the docs that say what CI runs.

## Proposed

- **A check of the citations of docs in code comments,** as `docs/spec.md, "Running it"`: `zimo-scorer` and `subexpectations` each have a script for it.
- **Paths to leave out,** as a setting, for a project whose `.gitignore` does not already leave them out.
- **Property tests of the rewrites:** a recorded page has no problem and no changed link; a file moved down by any number of lines is clean again after `--fix`, when its first lines are unique; and an edit changes no byte outside its link.
- **A byte order mark at a page's start,** which is counted as a character, so the columns of the page's first line are one too high; a linked file's is already dropped.
- **Rewriting reference links,** whose destination is in a definition.
- **The mutants of `split_line` that only Windows builds:** the function under `#[cfg(not(unix))]` in `src/main.rs` is never compiled on Linux, so every run of cargo-mutants on that file reports its three mutants as missed; either a `.cargo/mutants.toml` leaves the function out, or `docs/dev/testing.md`, "Mutation testing", says once that they are expected.
