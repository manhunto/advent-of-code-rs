---
name: new-year
description: Add support for a new Advent of Code year - use when the owner asks to add/handle a new year. Year enum variant, solutions module, resources dirs, default year, readme section, map file, commit.
argument-hint: "<year>"
model: haiku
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

# New year

Argument: `$ARGUMENTS` — a four-digit year `YYYY`. Stop if `src/solutions/yearYYYY/` already exists.

## Steps

1. `src/aoc/year.rs`: add a variant at the end of `enum Year` (variants stay in ascending order):
   ```rust
   #[value(name = "YYYY")]
   YearYYYY = YYYY,
   ```
2. `src/solutions/mod.rs`:
   - add `mod yearYYYY;` to the module list (sorted);
   - at the top of the `match puzzle_day.year() {` block in `solution()`, add:
     ```rust
     Year::YearYYYY => panic!("Day not exist"),
     ```
     (`/new-day` turns it into a `match i { … }` block with the first day; a single-arm
     `match` would fail clippy.)
3. Create `src/solutions/yearYYYY/mod.rs` as an empty file.
4. Create `resources/YYYY/inputs/.gitkeep` and `resources/YYYY/outputs/.gitkeep` (empty).
5. `src/main.rs`: switch the default year to the new one — the `use crate::aoc::year::Year::Year…;`
   import and `cli.year.unwrap_or(Year…)`.
6. `readme.md`: add above the previous year's `# …` section (copy the header format):
   ```
   # YYYY

   | Day | Solved | Part 1 time (ms) | Part 2 time (ms) |
   |-----|:------:|-----------------:|-----------------:|

   ```
7. Create `docs/map/YYYY.md`:
   ```
   <!-- Maintained by the /commit skill. Facts only: no hints, no diagnoses. -->
   # YYYY

   | Day | Title | Approach / techniques | Utils & crates used | Notes |
   |---|---|---|---|---|
   ```
8. Run `task checks`. It must pass.
9. Commit:
   ```
   feat: handle YYYY year

   Co-Authored-By: Claude <noreply@anthropic.com>
   ```
   Never push.

## Report

One short summary for the owner (in the language they used) and the next step: `/new-day 1`.
