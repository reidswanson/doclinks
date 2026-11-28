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
