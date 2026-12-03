# Domain notes

Background for working in this repo. Researched 2026-12-01.

## Advent of Code rules (https://adventofcode.com/2026/about)

- **AI:** "Should I use AI to solve Advent of Code puzzles? No. If you send a friend to the gym on your behalf, would you expect to get stronger? Advent of Code puzzles are designed to be interesting for humans to solve." This repo follows that: Claude does chores and mentoring, the owner solves puzzles (see the baskets in `CLAUDE.md`).
- **Redistribution:** "If you're posting a code repository somewhere, please don't include parts of Advent of Code like the puzzle text or your inputs." Inputs, answers, cached puzzle pages and rejected answers are git-ignored (`resources/*/{inputs,outputs,puzzles,invalid}`).
- **Examples in tests:** example blocks in test constants (and `resources/2023/examples/`) are technically puzzle text. Kept by the owner's choice; keep them minimal (just the block).
- **Leaderboard:** the global leaderboard was removed in 2025. Private leaderboards set their own rules.
- The r/adventofcode wiki could not be checked (reddit blocks automated fetching).

## Automation etiquette

- All requests go through `aoc-client`, which sends a User-Agent identifying the tool.
- Fetch once and cache to disk: inputs (`input`; `solve`/`bench` fetch a missing one once), answers (`output`), puzzle pages (`example`). Never fetch in a loop; re-download a puzzle page only with `example --refresh` (after part 1 is solved, to see part 2 — the `example-tests` skill does this once).
- Never submit answers (`solve -a…`) on the owner's behalf.

## Calendar

- 2015–2024: 25 days. From 2025: 12 days (`PuzzleDay::day_range_for_year`).
- Puzzles unlock at midnight EST (06:00 CET).
- Without `-d`/`-y` the CLI picks today's puzzle (`PuzzleDay::today`, AoC time UTC-5): in December today's day (capped at the year's last puzzle), otherwise day 1 of last year.

## Anatomy of a day

1. `src/solutions/yearYYYY/dayNN.rs` — `pub struct DayNN;` implementing `Solution` (`part_one`, `part_two` returning the answer's real type, e.g. `u64`; the trait says `impl Display`), example tests in `mod tests`.
2. `src/solutions/yearYYYY/mod.rs` — `pub mod dayNN;`
3. `src/solutions/mod.rs` — line `N => yearYYYY::dayNN::DayNN,` in the year's block of `solutions! { … }` (or `DayNN::default()` for stateful days).
4. `readme.md` — row in the year's table.

## Anatomy of a year

1. `src/aoc/year.rs` — one variant `#[value(name = "YYYY")] YearYYYY = YYYY,`.
2. `src/solutions/mod.rs` — `mod yearYYYY;` and a `YearYYYY { … }` block in `solutions! { … }`.
3. `src/solutions/yearYYYY/mod.rs`.
4. `resources/YYYY/inputs/.gitkeep`, `resources/YYYY/outputs/.gitkeep`.
5. `readme.md` — `# YYYY` section with an empty table, above the previous year.

## Knowledge maps (`docs/map/`)

- `utils.md` — every module in `src/utils/`: purpose, key API, what it is good for, where used.
- `<year>.md` — per day: title, approach of the existing code, utils/crates used, facts.
- Maintained by `/commit`. Facts only: no hints, no diagnoses of slowness or failures; for unsolved parts only the solved part's approach is described.
- Read only by `/hint`, `/optimize`, `/rust-review`, `/retro` and `/commit`.
