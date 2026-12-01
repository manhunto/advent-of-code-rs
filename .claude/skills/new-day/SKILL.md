---
name: new-day
description: Scaffold an Advent of Code day - solution file from template, registration, input, example test (ignored until solved), readme row, commit. Never writes solution logic.
argument-hint: "<day> [year]"
disable-model-invocation: true
model: haiku
context: fork
background: false
---

# New day

Arguments: `$ARGUMENTS` — `<day> [year]`. If the year is missing, use the default year from
`src/main.rs` (`cli.year.unwrap_or(YearYYYY)`). `NN` below = day with two digits, `N` = day
without leading zero.

You do scaffolding only. **Never write anything inside `part_one` / `part_two` bodies** and
never comment on how to solve the puzzle.

## Steps

1. Stop with a message if `src/solutions/yearYYYY/dayNN.rs` already exists, or if
   `src/solutions/yearYYYY/` does not exist (tell the owner to run `/new-year YYYY`).
2. Copy `${CLAUDE_SKILL_DIR}/day_template.rs` to `src/solutions/yearYYYY/dayNN.rs` and
   replace every `DayN` with `DayNN`.
3. Add `pub mod dayNN;` to `src/solutions/yearYYYY/mod.rs`, keeping the list sorted.
4. In `src/solutions/mod.rs`, inside the `Year::YearYYYY => match i {` block, add
   `N => Box::new(yearYYYY::dayNN::DayNN),` right before the `_ => panic!(...)` arm.
   If the year has no days yet, its arm is `Year::YearYYYY => panic!("Day not exist"),` —
   replace it with:
   ```rust
   Year::YearYYYY => match i {
       N => Box::new(yearYYYY::dayNN::DayNN),
       _ => panic!("Day not exist"),
   },
   ```
5. Run `cargo run -- -dN -yYYYY input`.
6. Run `cargo run -- -dN -yYYYY example`. Output format:
   ```
   Cached: resources/YYYY/puzzles/NN.html
   Title: <title>
   --- Part 1 ---
   [block 0]
   <code block>
   [emphasized] <values>
   --- Part 2 ---        (only if part 1 is already solved on the site)
   ...
   ```
   If it prints `Day not unlocked yet.` or an error, keep the placeholders, finish the other
   steps and report it.
7. Choose the example for part 1: usually the first block introduced with "For example".
   If unsure, read the cached HTML around the blocks. The expected answer is normally the
   **last** emphasized value of that part. Replace `__EXAMPLE__` with the block (verbatim,
   inside `r#"…"#`) and `__EXPECTED__` with the answer. If you cannot tell which block or value
   is right, leave the placeholders and say so — do not guess.
8. If `--- Part 2 ---` is present, add a `part_two_example` test the same way (also
   `#[ignore = "unsolved"]`; add a second constant `EXAMPLE_2` only if part 2 uses a different block).
9. Add a row to the `# YYYY` table in `readme.md`, in day order, matching existing rows:
   `| [Day N: <Title>](src/solutions/yearYYYY/dayNN.rs) |  | - | - |`
10. Run `task checks`. It must pass (example tests are ignored, so `"0"` is fine).
11. Commit only the files above:
    ```
    chore(N/YYYY): init day

    Co-Authored-By: Claude <noreply@anthropic.com>
    ```
    Never push.

## Report

One short summary for the owner (in the language they used): files created, whether the
example test is filled or left with placeholders, and how to run it:
`cargo test yearYYYY::dayNN -- --ignored`.
