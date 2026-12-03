---
name: commit
description: Commit current changes in this repo's Conventional Commit style; when a day part got solved, update readme stars/timings and the knowledge maps in docs/map. Use ONLY when the owner explicitly asks to commit in this turn, or has approved /rust-review findings (one commit per finding) - never on your own initiative after finishing work.
argument-hint: "[co-authored] [message hint]"
model: sonnet
context: fork
background: false
allowed-tools:
  - Read
  - Edit
  - Write
  - Bash(cargo run:*)
  - Bash(cargo test:*)
  - Bash(task checks)
  - Bash(git status:*)
  - Bash(git diff:*)
  - Bash(git log:*)
  - Bash(git add:*)
  - Bash(git commit:*)
  - Bash(mkdir:*)
  - Bash(touch:*)
---

# Commit

Arguments: `$ARGUMENTS` — an optional `co-authored` flag, then an optional message hint.

**Trailer decision — make it now:** if the arguments above contain the word `co-authored`, the commit message MUST end with a blank line and `Co-Authored-By: Claude <noreply@anthropic.com>` (use exactly this line, not a model-specific one). Otherwise add no trailer.

## 1. Understand the change

Run `git status`, `git diff` (and `git diff --staged`), `git log --oneline -15`. Never stage `.env`, inputs, outputs, cached puzzles or anything git-ignored.

## 2. Message style

- Day work: `type(N/YYYY): summary` — day without leading zero (`feat(14/2016): …`). Types: `feat` (solution/part), `fix`, `perf`, `refactor`, `test`, `chore`.
- General code or tooling: unscoped (`feat: …`, `refactor: …`, `chore: …`, `docs: …`).
- Lowercase imperative summary, no trailing period. Body only if it adds information.
- Attribution: follow the trailer decision above (`git commit -m "<summary>" -m "Co-Authored-By: …"`). You cannot see who wrote the code; the caller decides through the `co-authored` argument.
- One commit; split only when the diff obviously mixes unrelated changes. Never push.

## 3. When a day part became solved

A part is solved when `cargo run --release -- -dN -yYYYY solve` prints its answer with ✅ (expected answers come from `cargo run -- -dN -yYYYY output`; run it if the part shows ❔).

1. If that part's test has `#[ignore = "unsolved"]` and `cargo test yearYYYY::dayNN -- --ignored` passes for it, remove the attribute.
2. Refresh the readme row (see "Readme timings" below).
3. Update the day's row in `docs/map/YYYY.md` (create the file with the same header as the other years and/or the row if missing, keep columns `Day | Title | Approach / techniques | Utils & crates used | Notes`):
   - Approach: terse technique keywords of how the code solves the **solved** parts only.
   - Utils & crates: `crate::utils` modules and external crates actually used.
   - Notes: **facts only** — timing ≥ 100 ms, "Part 2 unsolved", stateful struct. Never a diagnosis (why it is slow, what is wrong, what would be better).

## 4. When `src/utils/` changed

Update `docs/map/utils.md`: the module's entry (purpose, types, key API as short signatures, "Good for", "Used in" as `YYYY/dayNN`). New module → new entry in the same format. Then refresh the readme rows of every day listed in "Used in" of the changed modules (see below). This can take a while for slow days — say how many days you are re-measuring.

## Readme timings (part of the same commit)

Whenever the commit touches a day's solution code — a newly solved part, but also `fix`, `perf` or `refactor` of `src/solutions/yearYYYY/dayNN.rs` — or a util that day uses, run `cargo run --release -- -dN -yYYYY bench --readme` for that day and **include the readme change in the same commit**. Never make a separate "update readme timings" commit. Do not edit the stars/timing cells by hand. If bench refuses (part 1 shows ❔), run `cargo run -- -dN -yYYYY output` first; if it still refuses, commit without it and say so.

## 5. Finish

Run `task checks`; it must pass before committing. Report the commit hash, the message, and whether the trailer was added (and which arguments you received). If this commit marks part 1 as newly solved, end the report with: "Next: `example-tests 2 N YYYY` (part 2 example tests)."
