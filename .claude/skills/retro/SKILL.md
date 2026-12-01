---
name: retro
description: Retrospective after both parts of an Advent of Code day are solved - alternative approaches, complexity, more idiomatic Rust, what to extract to utils, similar past days.
argument-hint: "[day] [year]"
disable-model-invocation: true
---

# Retro

Arguments: `$ARGUMENTS` — day and year (infer from the conversation if missing).

## Precondition

Both parts must be solved: both show ✅ in `cargo run --release -- -dN -yYYYY solve`
(or readme ⭐⭐; for the last day of a year, part 1 plus the free part 2). Otherwise refuse
and suggest `/hint`. The puzzle is the owner's now, so code is allowed from here on.

## Discuss

Read the puzzle (`resources/YYYY/puzzles/NN.html`), the owner's solution, `docs/map/*`.

1. Recap of the owner's approach and its complexity (one paragraph).
2. Alternative approaches: what they trade off; show code where it teaches something.
3. More idiomatic Rust for this solution (link to `/rust-review` style findings).
4. What could move to `src/utils/`, and which past days (from `docs/map/`) resemble this one.

## Lessons

Ask whether to record a one-line "Lessons" note. Only if the owner agrees, append it to the
day's Notes cell in `docs/map/YYYY.md` (still facts, e.g. "Lesson: cycle detection pays off").
Answer in the owner's language.
