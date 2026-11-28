# Roadmap

Status: **record**.

Planned work is agreed, in rough order.
Proposed work is not yet agreed.
A finished task moves to [changelog.md](changelog.md) in the same commit as the work.

## Planned

- **The move from `zimo-scorer`:** the crate `zimo-doclinks`, its tests and its page, as `doclinks` 0.1.0.
- **Records:** a link carries hashes of the text it points at, so that a link that drifted fails and one whose code changed is noted; with `--fix`, `--record`, `--strict` and a settings file, as 0.2.0.

## Proposed

- **A check of the citations of docs in code comments,** as `docs/spec.md, "Running it"`: `zimo-scorer` and `subexpectations` each have a script for it.
- **Paths to leave out,** as a setting, for a project whose `.gitignore` does not already leave them out.
- **Rewriting reference links,** whose destination is in a definition.
