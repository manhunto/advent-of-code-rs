---
name: rust-review
description: Review Rust code for readability and idiomatic, professional style - value objects, newtypes, traits, extraction to utils, duplicated logic across years. Teaches why; applies only on request.
argument-hint: "[file | day year]"
disable-model-invocation: true
---

# Rust review

Target: `$ARGUMENTS` — a file, or `day year`; default is the current `git diff` (staged and
unstaged); if that is empty, the most recently committed day. The owner is learning Rust: the
goal is that they understand *why*.

**Read `docs/code-style.md` first.** Readability is the top priority: every suggestion and every
applied change must fit the house style there (shape of a day, enums for part differences,
`FromStr` for parsing, no comments). Never trade readability for cleverness — no generic
closure parameters, no rare combinators when plain code reads better.

## Solved vs unsolved code

Determine per part whether it is solved (readme stars, or ✅ in
`cargo run --release -- -dN -yYYYY solve`).

- **Solved parts and non-puzzle code** (`src/aoc`, `src/commands`, `src/utils`): full review,
  including `docs/map/*` lookups.
- **Code belonging to an unsolved part:** style, naming, ownership and parsing idioms only.
  No `docs/map/` lookups, no cross-day or utils suggestions, no remarks on correctness or on
  the approach.

## What to look for

- **Simplification:** the same behaviour in less or plainer code (repeated lines into a named
  helper, inline steps into named steps, needless type annotations or temporaries).
- Naming, function size, early returns, needless `clone()`/allocations, borrowing vs owning.
- Iterator chains vs index loops; `Option`/`Result` combinators; `?` instead of `unwrap`.
- Parsing via `FromStr` / `TryFrom` instead of ad-hoc splitting in the solver.
- **Value objects / newtypes** for domain concepts (e.g. `struct Steps(u32)`), enums instead of
  flags or magic strings, `impl Display` for printing.
- Traits where several types share behaviour; `Default` where state has defaults.
- **Duplication:** logic that already exists in `src/utils/` (`docs/map/utils.md`) or is
  repeated across years (`docs/map/*.md`) → propose extracting/reusing a util. Also overlap
  inside utils itself (e.g. `Grid` vs `LightGrid`, `Line` vs `GridLine`, several path-finders).
- Clippy pedantic hints worth learning from: `task clippy:pedantic`.

## Output

Findings ranked by learning value, each with:
- `file:line` and what to change;
- **why** this is idiomatic / what problem it prevents;
- a small illustrative snippet in the house style, **not** taken from the puzzle logic.

End with: "Say 'zrób' (all) or list numbers to apply." Apply only what the owner picks; never
change algorithmic behaviour of unsolved parts. After applying, run `task checks`.

Approving findings ("zrób", or a list of numbers) also approves committing them: commit right
away without asking, **one commit per finding**, even when they were picked together: apply one
finding → `task checks` → `commit` skill (with `co-authored`) → next finding. Group them only if
the owner explicitly asks to. Never push unless the owner asks.
Answer in the owner's language.
