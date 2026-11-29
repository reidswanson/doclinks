# Changelog

Status: **record**.

Finished tasks, newest first, under the version that has them.
A change that leaves the command and the library as they are has no version, and its line has only its date.

- 2026-11-29: the workflow and conventions pages are copies of the pages the maintainer's projects share, with the page of exceptions beside them; the entry lists the rules the copies add ([decisions](decisions.md#2026-11-29-the-workflow-and-conventions-pages-are-copies-kept-the-same-in-every-project)).
- **0.2.0**, 2026-11-28: a link carries a record of the text it pointed at ([the specification](../spec.md#the-record), [decisions](decisions.md#2026-11-27-a-link-carries-a-record-of-what-it-pointed-at)): a link whose first line lost its text is a problem, and so is one whose lines were edited while the recorded ones stand whole elsewhere; any other link whose lines were edited is listed and fails under `--strict`; `--fix` puts a link that moved back on its lines, and `--record` records a page's links, or those of one line of it; `doclinks.toml` sets whether a link's text must name an item on its first line and whether a record is required, which it is by default, so a project moving from 0.1.0 records its pages with `doclinks --record` first, or sets `records = "optional"`; `check_files` and `check_tree` take an `Options`, which `Options::load` reads from `doclinks.toml`; `fix_files`, `fix_tree` and `record_files` are `--fix` and `--record` as functions; and the report's summary gains `changed`.
- **0.1.0**, 2026-11-27: the check of links from docs to lines of code, moved from `zimo-scorer`'s crate `zimo-doclinks` with its tests and its page ([the specification](../spec.md)).
