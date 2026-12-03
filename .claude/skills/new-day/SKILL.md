---
name: new-day
description: Scaffold an Advent of Code day - use when the owner asks to add/init/start a day (e.g. "dodaj dzień 2"). Solution file from template, registration, input, part 1 example tests via the example-tests steps (ignored until solved), readme row, commit. Never writes solution logic.
argument-hint: "<day> [year]"
model: haiku
context: fork
background: false
allowed-tools:
  - Read
  - Edit
  - Write
  - Bash(sed:*)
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

# New day

Arguments: `$ARGUMENTS` — `<day> [year]`. If the year is missing, use the last variant of `enum Year` in `src/aoc/year.rs`. `NN` below = day with two digits, `N` = day without leading zero.

You do scaffolding only. **Never write anything inside `part_one` / `part_two` bodies** and never comment on how to solve the puzzle.

## Steps

1. Stop with a message if `src/solutions/yearYYYY/dayNN.rs` already exists, or if `src/solutions/yearYYYY/` does not exist (tell the owner to run `/new-year YYYY`).
2. Run `cargo run -- -dN -yYYYY input` (works before the day is registered). If it prints `Day not unlocked yet.` or an error, **stop without creating anything** and report it.
3. Run `cargo run -- -dN -yYYYY example`. Output format:
   ```
   Cached: resources/YYYY/puzzles/NN.html
   Title: <title>
   --- Part 1 ---
   [block 0]
   <code block>
   [emphasized] <value> | <value> | ...
   --- Part 2 ---        (only if part 1 is already solved on the site)
   ...
   ```
   If it fails, continue with `?` as the title, leave the template placeholders for step 7's `todo!` fallback, and report it.
4. Copy `${CLAUDE_SKILL_DIR}/day_template.rs` to `src/solutions/yearYYYY/dayNN.rs` and replace every `DayN` with `DayNN`.
5. Add `pub mod dayNN;` to `src/solutions/yearYYYY/mod.rs`, keeping the list sorted.
6. In `src/solutions/mod.rs`, inside the `YearYYYY { … }` block of `solutions! { … }`, add `N => yearYYYY::dayNN::DayNN,` as the last line (days in ascending order). An empty block `YearYYYY {}` becomes:
   ```rust
   YearYYYY {
       N => yearYYYY::dayNN::DayNN,
   }
   ```
7. Write the part 1 example tests: read `.claude/skills/example-tests/SKILL.md` and follow its steps 3–6 for part 1 (the page is already cached by step 3 here). Skip its step 7 — the init commit below includes the tests.
8. If `--- Part 2 ---` is already present (the day is scaffolded after part 1 was solved on the site), do the same for part 2.
9. Add a row to the `# YYYY` table in `readme.md`, in day order, matching existing rows: `| [Day N: <Title>](src/solutions/yearYYYY/dayNN.rs) |  | - | - |` If there was no `Title:` line, use `?` as the title and mention it in the report.
10. Run `task checks`. It must pass (example tests are ignored, so the template `0` is fine).
11. Commit only the files above:
    ```
    chore(N/YYYY): init day
    ```
    Never push.

## Report

One short summary for the owner (in the language they used): files created, how many example tests were written (or left as `todo!`), and how to run them: `cargo test yearYYYY::dayNN -- --ignored`.
