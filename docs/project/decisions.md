# Decisions

Status: **record**.

Choices where there were significant alternatives, newest first.
Each records what was decided and why, so it isn't reopened by accident.
Open work is in [roadmap.md](roadmap.md).

## 2026-11-27: The check is a repository of its own, used by a pinned tag

- **Decided:** `doclinks` is a public repository holding one crate, a library and a command; a project depends on a tag of it, as a git dev-dependency or an installed command.
- **Why:** two projects had each written the check, with different rules; a public project's CI must be able to fetch it; a tag means a change reaches a project only when it moves the pin.
- **Costs:** a release is a step of its own; a project's first build fetches and builds `pulldown-cmark`, `ignore`, `toml` and `serde`.
- **Alternatives:** a crate inside `zimo-scorer`, run by other repositories by its sibling path, which tied them to the scorer's `main`; a repository of all the user's tools, which would have to be public as a whole and would version unrelated tools by one tag; crates.io, not needed yet.
