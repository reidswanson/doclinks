# Testing

Status: **built**.

## Where tests live

- Unit tests are inline with the module they test.
- Integration tests are in `tests/`; `cargo test` runs both.

| Target | What it holds |
|---|---|
| `tests/golden.rs` | Each golden case under `tests/golden/`: a Markdown text's report against the file beside it |
| `tests/tree.rs` | The walk under `.gitignore`, with and without a `.git`; several files and whole trees checked; and the errors and problems that need files a golden case can't hold |
| `tests/settings.rs` | The settings file: its keys, its defaults and its errors |
| `tests/rewrite.rs` | `--fix` and `--record`: each page before and after |
| `tests/cli.rs` | The `doclinks` command's output and exit status |
| `tests/repository.rs` | This repository's own pages have no bad link to a line of code |

## Which test to write

[Workflow](workflow.md#which-test-to-write) has the rule, and tests are written before the code they test.
Tests come from [the specification](../spec.md), not from the code.

- **Golden files** for a report seen from outside: `tests/golden/<directory>/<case>.case`, a Markdown text, beside `<case>.expected`, the report's text.
  A case's extension is not `md`, so that rumdl and the check of this repository pass it by.
  A new case is a new pair of files.
  A case is checked under the settings of its top directory: `valid/` and `errors/` without requiring records, `records/` with the defaults, and `unnamed/` with the name rule off.
  The cases link to the files of `tests/golden/code/`.
- **Property tests** for what holds on every input; none yet.
- **Tree tests** for what needs a file system made for the test: `tempfile` directories.
- **Unit tests** for what those can't reach cheaply, as one test over a table of cases.

## Mutation testing

[cargo-mutants](https://mutants.rs/) changes the code in small ways, one at a time, and runs the tests on each change; a change no test notices is a gap in the tests, or code that isn't needed.
It closes each piece of work.

```sh
cargo mutants -j 4 -f src/link.rs
```

The results are written to `mutants.out/`, which git ignores.
No page here links to a line of this repository's code.
When one does, a mutant that moves a linked line or edits a link's first line fails `tests/repository.rs`, which would count the mutant as caught: the plan that adds the link also adds a `.cargo/mutants.toml` that passes `--skip` with that test's name to every run, as [the README](../../README.md#using-it) tells a project to.
