# Workflow

Status: **built**.

How work is planned, tested, committed and merged in this repository.
`CLAUDE.md` adds what is particular to Rust and to this repository's checks, and [Testing](testing.md) says where tests live and how to run the mutation tool.
The choices behind this page are in [decisions](../project/decisions.md#2026-11-27-work-is-planned-in-pieces-built-test-first-and-merged-a-plan-at-a-time).

## Plans

Work of more than one step starts with a plan, and the plan is approved before anything is written.
"Frontier" is the most capable model available, "lower tier" a cheaper one no weaker than Opus 5.5, and "any tier" any model.
A plan is written by a frontier model and [reviewed](#reviewing-a-plan) before it is approved.
A plan is a directory, `.claude/plans/<timestamp>-<name>/`, in the repository that does most of the work.
The timestamp is `%Y%m%dT%H%M%S`, as in `20261009T134205-some-plan/`.
A plan is not in git: the repository's docs, roadmap, changelog and decisions are written from it and never cite it.

| File | What it holds |
|---|---|
| `README.md` | The context, the pieces in order with each one's status and what it depends on, and what the plan leaves out. Every session reads it, so it stays short. |
| `design.md` | The engineering specification: everything needed to build the plan, with nothing left to ask or to choose. |
| `decisions.md` | A dated log, newest last, of every choice made after the plan was approved. |
| `pieces/NN-name.md` | One piece of the work, from [the piece template](#the-piece-template). |
| `review.md` | The reviews of the plan, before it is approved ([Reviewing a plan](#reviewing-a-plan)) and once it is built ([Finishing a plan](#finishing-a-plan)): one section per review, with the model, the date and numbered findings, each marked fixed or declined with its reason. |

The first line under each file's title names the model that wrote it, as in `Written by: Opus 5.5`.
`design.md` is a rigorous engineering specification, not a sketch.
Someone who has read it and their piece file, and nothing else of the plan, can build the piece exactly, without asking a question or making a choice of their own.
For everything the plan adds or changes, it gives:

- **The interface:** exact signatures, type definitions and error types, each with its documented behaviour.
  The repository's `CLAUDE.md` says what that means in its language.
- **The behaviour:** what each function gives for every kind of input, the edge cases included; each error with the condition that raises it and its exact message; and the algorithm, wherever more than one would fit the signature.
- **The formats:** every file, output and message the work reads or writes, byte for byte where a test compares it.
- **The layout:** each file and directory created or changed, and each dependency or setting added.
- **The test inputs,** where the plan's tests are data: each case's input in full, and what its expected output must show.
- **The algorithm pages:** each significant algorithm the plan adds or changes, and the page of the developer docs that explains it, as the repository's conventions ask.
- **The reasons:** for each choice, what was turned down and why, so that no session reopens it.

A plan that changes no code still specifies its formats, its layout and the content of what it writes.
A gap found later is a defect of the plan: the choice is logged under the piece's "Decisions", and `design.md` is corrected where it stands.
It is a blueprint, not the code: it says what must hold, and leaves the bodies to the implementer.
A plan of one piece may be a single file, `<timestamp>-<name>.md`, with the template's sections.
After writing a plan to its directory, stop and ask for instructions.

### Reviewing a plan

A plan is reviewed before it is approved, since every piece builds from it and a fault in it reaches all of them.

1. **Reviews of the plan,** each in a session of its own that has not read its author's reasoning: as many as the user wants, by a model of any tier, the last by a frontier model.
   Each reads the whole plan and writes numbered findings, each with its fix, to its `review.md`.
2. **The user decides each finding:** to fix, or declined with its reason, marked in `review.md`.
3. **A frontier session revises the plan** where it stands.
4. **The review is repeated** when its fixes were serious; the user decides when to stop, the last review is a frontier one, and the plan is approved once its findings are closed.

The review asks:

- **Completeness:** could each piece be built from `design.md` and its piece file alone, with no question to ask and no choice to make?
- **Tests:** does each piece's test specification cover what the piece must do, its edge cases and errors included?
- **Approach:** is the plan the right way to solve its problem, and are its pieces small and in the right order?
- **Records:** does it name every page, roadmap line, changelog entry and decision the work will change?

### Editing a plan

- **Edit in place.**
  `design.md` and the piece files say what is true now.
  When something changes, change the text where it stands, and add a dated line to `decisions.md` that says what changed and why.
- **No appended sections.**
  Never add a section such as "After the review" to a file: a reader should not have to reconcile a text with its corrections.
- **A fix is a piece.**
  Work that a review adds after its piece is Done becomes a new numbered piece, not a section of the old one.
- **A choice the specification didn't make** is written under "Decisions" in its piece file when it is made.
- **A session reads `README.md` and its own piece file**, and `design.md` where the piece cites it.
  It shouldn't need the rest.

### Status

A piece has one status, in its file and in the `README.md` table: Planned, Tests approved, Implemented, Reviewed or Done.
Done is set only when the user says so, after the last review.

### The piece template

```markdown
# Piece NN: <name>

Written by: <model>

Status: Planned

Depends on: <pieces, or none>

## Goal

What the piece adds, in a few sentences, and what it leaves to later pieces.

## Files

Each file the piece creates or changes. A session changes nothing outside them.

## Specification

The piece's part of `design.md`, by section name, and anything narrower than it.

## Test specification

Each test to write: what it checks, the rule or doc it comes from, and its kind
(golden file, property test or unit test).

## Decisions

Dated. Each choice the specification didn't make, with what was chosen and why.

## Reviews

One subsection per review: the model, the date, and numbered findings.
The revision marks each finding fixed, or declined with its reason.

## Verification

The commands that show the piece is finished, and the mutation gate's result.
```

## The cycle for a piece

A piece of code is built test-first.
Each step is a session of its own, so that no reviewer has read its author's reasoning.
The plan has already fixed what the piece builds: `design.md` its signatures, and the piece file its test specification.

1. **Stubs** (any tier): the piece's types and signatures from `design.md`, with bodies that only fail (`todo!()` in Rust, `raise NotImplementedError` in Python).
2. **Tests** (lower tier): the tests, from the test specification.
   They compile, and each fails at a stub.
3. **Review of the tests** (lower tier).
4. **Revision of the tests** (lower tier).
5. **Review of the tests** (lower tier, or frontier if the user chooses), which also asks whether the test specification was right.
6. **Revision of the tests** (the tier of step 5).
   The piece is now Tests approved.
7. **Implementation** (lower tier): the code, until the tests and the repository's checks pass.
   The piece is now Implemented.
8. **Review of the implementation** (lower tier).
9. **Revision of the implementation** (lower tier).
10. **Review of the implementation** (lower tier, or frontier if the user chooses), which also asks whether the specification was the right way to solve the problem.
11. **Revision of the implementation** (the tier of step 10).
12. **The mutation gate:** run the repository's mutation tool on the piece's code.
    Each mutant that survives is a missing test, code that isn't needed, or a change with no effect, and the piece file says which.
    The piece is now Reviewed.

The rules of the cycle:

- **Tests come from the specification, the docs and the rules**, or from a brute-force reference, never from the implementation.
- **The implementer changes no test and no stub's signature.**
  If one looks wrong, it stops and reports; a frontier session decides whether the test or the specification changes, and the change is logged.
- **A gap in the plan stops the step that finds it.**
  The session reports it, and a frontier session corrects the plan, as [Plans](#plans) says, before the step goes on.
- **Every review is a full review**, written into the piece file's "Reviews".
  The first review of the tests and of the implementation also checks the plain things: every case of the test specification is there, nothing outside the piece's files changed, the checks pass, and an implementation commit touched no test.
- **Every finding comes with a fix,** in every review, of a plan or of a piece: at least one, and with more than one, which the reviewer would take and why.
- **A review round is repeated** when the last one found something serious; the user decides when to stop.
- **A piece with no code** (docs, records, configuration) is written, reviewed once and revised.

## Finishing a plan

A plan of more than one piece ends with a review of the plan as a whole, before its feature branch is merged.
Each piece's reviews saw one piece; this one sees what the pieces add up to.

1. **Reviews of the plan,** each in a session of its own, once every piece is Done and squashed into the feature branch: as many as the user wants, by a model of any tier, the last by a frontier model.
   Each reads `README.md`, `design.md` and the feature branch's whole change against `main`, and writes numbered findings, each with its fix, to the plan's `review.md`.
2. **The user decides each finding:** to fix, or declined with its reason, marked in `review.md`.
3. **Each fix is a new numbered piece**, built with [the cycle for a piece](#the-cycle-for-a-piece).
4. **The review is repeated** when its fixes were serious; the user decides when to stop, the last review is a frontier one, and the plan is merged once its findings are closed.

The review asks:

- **Purpose:** does the plan as built do what its `README.md` says it is for, with nothing of `design.md` missing and nothing left unjoined between pieces?
- **Redundancy:** did the pieces add anything twice: helpers, types, tests or docs that repeat each other, or something the repository already had?
- **Simplification:** with the whole implementation in view, what could be simpler or better: an abstraction only one caller uses, a layer the later pieces made needless, a design the code shows was not the best?
- **Quality:** is the whole as readable, maintainable and efficient as the repository's goals ask?
- **Records:** do the docs, changelog, decisions and benchmarks agree with what was built, and does each significant algorithm have its page, with links that point at the code as it now is?

## Which test to write

- **Golden files** for behaviour seen from outside: an input beside its expected output, a directory of them run by one test function, so that a new case is a new file.
  Malformed inputs are golden files too, each beside the errors it should give.
  An expected output is written or read line by line by hand, and never accepted from the implementation unread.
- **Property tests** for what holds on every input: it returns, its invariants hold, a round trip gives back what went in, it agrees with a brute-force reference.
  A property test is as good as its generators, so run the mutation tool against it alone to see what it reaches.
- **Unit tests** for what those two can't reach or pin down cheaply: a private helper with intricate logic, a limit that is hard to hit from outside.
  One test over a table of cases, not many tests that differ by a value.
- **The mutation tool decides what is redundant:** a unit test that catches no mutant the integration tests miss is a candidate to remove.

## Branches and commits

- **A feature branch per plan**, off `main`, named for the plan.
  A plan of one piece has none: its piece branch is off `main` and is squashed into `main`.
- **A branch per piece**, off the feature branch's tip, with one piece open at a time unless two are independent.
- **A commit per step** on the piece branch, for each step that changes the repository.
  These commits need not pass the tests.
  Their messages name the piece and the step: `Piece 3 (stubs)`, `Piece 3 (tests): write`, `Piece 3 (tests): revise after review 2`, `Piece 3 (impl): write`, `Piece 3 (impl): revise after review 1`.
- **A finished piece is squashed into the feature branch** (`git merge --squash`, then one commit whose message describes the piece), once it is Done.
  That commit passes every check, and holds the records the piece moved: its changelog entry, its decisions, its benchmark entry.
  Its branch is then deleted (`git branch -D`), and the next piece starts from the feature branch's tip, never from an old piece branch.
- **A finished plan is merged into `main` with `git merge --no-ff`**, never squashed, so `git log --first-parent main` shows one line per plan and the commits under it are one per piece.
  A plan is finished when every piece is Done and [its review](#finishing-a-plan) is closed.
  The roadmap's task moves to the changelog in the plan's last piece; a piece the plan's review adds corrects that entry if it changes what was built.
- **If `main` moves while a feature branch is open**, merge `main` into it between pieces.
- **An agent asks before it commits, merges or deletes a branch**, each time.
