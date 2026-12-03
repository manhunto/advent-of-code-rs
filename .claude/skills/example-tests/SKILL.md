---
name: example-tests
description: Write ignored example tests for one part of an Advent of Code day from the puzzle text - used by new-day for part 1, started right after part 1 is committed as solved (for part 2), or when the owner asks to (re)write a day's example tests. Fetches the puzzle page (refresh for part 2), pairs every example with its answer, one test per multi-line example. Never writes solution logic.
argument-hint: "<part> [day] [year]"
model: sonnet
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
---

# Example tests

Arguments: `$ARGUMENTS` — `<part> [day] [year]`, part is `1` or `2`. If the day or year is missing, use the highest `dayNN.rs` in the last variant of `enum Year` (`src/aoc/year.rs`). `NN` below = day with two digits, `N` = day without leading zero; `part_P` = `part_one` or `part_two`.

You write tests only. **Never write anything inside `part_one` / `part_two` bodies** and never comment on how to solve the puzzle.

## Steps

1. Stop with a message if `src/solutions/yearYYYY/dayNN.rs` does not exist (tell the owner to run `/new-day N YYYY`). If the file already has real (non-placeholder) tests for this part, stop and report, unless the caller asked to rewrite them.
2. Get the puzzle page:
   - Part 1: `cargo run -- -dN -yYYYY example` (uses the cache).
   - Part 2: part 1 must be solved (✅ for part one in `cargo run --release -- -dN -yYYYY solve`), otherwise stop. Then fetch the page **once** with `cargo run -- -dN -yYYYY example --refresh`. If the output has no `--- Part 2 ---`, stop and report (part 1 is probably not submitted yet). Never refresh twice.
3. Read the part's text, not only the `example` output: `sed -e 's/<[^>]*>//g' resources/YYYY/puzzles/NN.html` (part 2 starts at `--- Part Two ---`). Answers are often stated in words ("each of these maps contains one square", "two squares") and are then missing from the emphasized values. Copy example blocks verbatim from the `example` output (HTML entities are already decoded there). Code blocks that only illustrate steps of a walkthrough are not examples.
4. Pair each example input with its answer, in page order, and pick one of three shapes:
   - **One example block** (usually introduced with "For example"; its answer is normally the **last** emphasized value of the part): one `EXAMPLE` constant and one `part_P_example_test`. For part 1 this fills the template — replace `__EXAMPLE__` with the block (inside `r#"…"#`) and `__EXPECTED__` with the answer.
   - **Several multi-line example blocks, each with its own answer** (e.g. 2026/day03: ten small maps): one constant and one test per example, numbered in page order. Several blocks that share one sentence ("These maps each contain two squares") each still get their own constant and test.
     ```rust
     const EXAMPLE_1: &str = r#"#...#
     #...#"#;

     #[test]
     #[ignore = "unsolved"]
     fn part_one_example_1_test() {
         assert_eq!(1, DayNN.part_one(EXAMPLE_1));
     }
     ```
   - **Short one-line inputs in the prose** (e.g. 2026/day02: "a program `obbvb` … total distance of `16`"): no constant, one `assert_eq!` per example in a single `part_P_example_test`:
     ```rust
     assert_eq!(16, DayNN.part_one("obbvb"));
     assert_eq!(11, DayNN.part_one("roygbv"));
     ```
   Part 2 very often reuses part 1's example ("using the same example"): reuse the existing constant(s). A new block gets the next free `EXAMPLE_N` (rename a lone `EXAMPLE` to `EXAMPLE_1` first if numbering starts).
5. Write the tests into `mod tests` of `dayNN.rs`: constants grouped at the top of the module, part 2 tests after the part 1 tests, every new test `#[ignore = "unsolved"]`. Expected values are bare numbers (`assert_eq!(16, …)`). The template returns `u64`; if an answer is not a whole number, change that part's return type to `String` (and `0` to `String::new()`) and quote the expected values. If you cannot tell which block or value is right, do not guess: make that test's body `todo!("fill in the example")` and say so (for part 1 from the template, also remove `use super::*;` and the `EXAMPLE` constant, otherwise clippy fails on unused items).
6. Run `task checks` (must pass), then `cargo test yearYYYY::dayNN -- --ignored`: the new tests must compile and run (they fail against the template `0`, which is expected).
7. Commit, unless you were started from `new-day` (its init commit includes these tests): stage only `src/solutions/yearYYYY/dayNN.rs`, message `test(N/YYYY): add part P example tests`, no Co-Authored-By trailer (mechanical, like scaffolding). Never push.

## Report

One short summary for the owner (in the language they used): how many examples and tests, the expected values in page order, anything left as `todo!`, the commit hash, and how to run them: `cargo test yearYYYY::dayNN -- --ignored`.
