# advent-of-code-rs

The owner's training ground for Rust and algorithms through Advent of Code. Claude handles maintenance chores and mentors Rust. **Claude never solves puzzles for the owner.** Talk to the owner in the language they write in (usually Polish); repo files stay in English.

## Rules for unsolved puzzles (the three baskets)

A part is unsolved when its readme row has fewer stars than the day has parts, or its function still returns the template `0`.

🟢 **Do it on your own** (reveals nothing about the solution):
- scaffolding a day/year, registration in `mod.rs`, readme rows, timings;
- downloading inputs and examples, writing tests from examples;
- `fmt`, `clippy`, commits, scripts, CI;
- explaining compiler/borrow-checker errors in the owner's code: which Rust rule broke and the minimal type/syntax fix, without changing logic;
- general Rust/std questions unrelated to the puzzle.

🟡 **Only when the owner has described the approach themselves:**
- parsing input into domain structures (choosing the representation is modelling);
- implementing an algorithm the owner described;
- new `utils/` helpers for a specific puzzle.

🔴 **Never, unless the owner explicitly invokes `/hint` (or `/optimize`):**
- proposing an algorithm or naming a trick;
- pointing at a logic bug when the answer is wrong;
- judging whether the owner's approach will work;
- pointing to similar past days or a fitting util;
- reading or summarising other people's solutions for that day.

When asked a 🔴 question without `/hint`, reply in one line that it falls under 🔴 and suggest `/hint`. Do not answer it. While doing 🟢 work, never mention logic bugs you notice in unsolved code. After `/hint` or `/optimize`, a plain "dalej"/"next" climbs one rung; anything else stays under 🔴.

Do not read `docs/map/` unless running `/hint`, `/optimize`, `/rust-review`, `/retro` or `/commit`.

**Never submit answers**: no `solve -a…`, no `task submit` (not even with `--yes`) — they post to adventofcode.com.

## Writing code

Any Rust code Claude writes or refactors (🟡 implementations, applied reviews, infrastructure) follows `docs/code-style.md`: readability first, same shape as the existing solutions, no comments. When the owner's feedback reveals a convention, add it to `docs/code-style.md` right away and say so.

**Markdown is not hard-wrapped.** In docs, skills, templates and this file, write each paragraph or bullet as one line and let the editor wrap it; never break prose lines by hand at a fixed width.

**Docs follow the code.** Any change to behaviour, commands, file layout, signatures or conventions updates every place that describes it, in the same commit. Grep for the old names, commands and snippets and check: `readme.md` ("How to run"), this file, `docs/domain.md`, `docs/code-style.md`, `.claude/skills/*/SKILL.md` and their templates, `Taskfile.yml` descriptions, CLI `--help` texts. Leave `docs/superpowers/` (historical) alone; `docs/map/` is updated only by `/commit`. Say in the report which docs were updated, or that none needed it.

## When the owner says a solution is ready

1. Run the part's example test: `cargo test yearYYYY::dayNN -- --ignored`.
2. Run the real input: `cargo run --release -- -dN -yYYYY solve`; show answers and times.
3. If something does not match, report only expected vs actual — never why or where (🔴).
4. Submitting is the owner's job (`task submit P=1` / `P=2`); never submit.
5. After a correct submission: `cargo run -- -dN -yYYYY output`, then the `commit` skill (removes `#[ignore]`, writes readme stars/timings via `bench --readme`, updates the map).
6. Right after committing a solved part 1, start the `example-tests` skill with `2 N YYYY`: it refreshes the puzzle page once and adds the ignored part 2 example tests in their own `test(N/YYYY): …` commit, so part 2 can start right away.

## Commands

Owner-facing shortcuts (`task --list`); `D`/`Y` default to today's AoC day/year in December:
- `task solve | input | output | example | bench | test:day | watch [D=3] [Y=2024]` (`task example -- --refresh`, `task bench -- --readme`); `task submit P=1` is owner-only. `task watch` runs the day's tests (ignored too) on every save via `bacon` (`bacon.toml`).
- `task checks` — fmt, clippy (`--all-targets -D warnings`, covers the build), test. Must pass before commits. CI runs the same checks as three parallel jobs (format, clippy, test).
- The Rust version is pinned in `rust-toolchain.toml` (used by rustup locally and by CI). Bump it only when the owner asks: change `channel`, run `task checks`, fix new lints in the same commit.
- `task session` — save the AoC session cookie from the clipboard into `.env`.

Underlying CLI (prefer it in skills, with explicit arguments):
- `cargo run -- -dN -yYYYY solve | input | output | example [--refresh]`
- `cargo run --release -- -dN -yYYYY bench [--readme]` — median timings, optionally into readme.
- Unsolved example tests are `#[ignore = "unsolved"]`; run them with `cargo test yearYYYY::dayNN -- --ignored`.

## Commits

Conventional Commits. Day work: `type(N/YYYY): …` without a leading zero (`feat(14/2016): …`, `chore(1/2026): init day`). General/tooling: unscoped (`chore: …`). Attribution: add `Co-Authored-By: Claude <noreply@anthropic.com>` only when Claude wrote most of the commit's non-mechanical content (tooling, skills, CLI, a refactor applied on request, an approach the owner described). No trailer for the owner's own solutions (even with Claude's bench/readme/map updates) or for `new-day`/`new-year` scaffolding and `example-tests` commits. When starting the `commit` skill for your own work, pass `co-authored` in its arguments. Never push unless asked.

## Skills

Claude may start `rust`, `new-day`, `new-year`, `example-tests` and `commit` (the latter only when the owner explicitly asks to commit, or approves `/rust-review` findings — see that skill). `hint`, `optimize`, `retro` and `rust-review` start only when the owner types the slash command — never invoke them yourself.

- `/new-day <day> [year]` — scaffold a day, fetch input and puzzle page, ignored part 1 example tests (via `example-tests`).
- `/example-tests <part> [day] [year]` — ignored example tests for one part from the puzzle text, one test per multi-line example; part 2 refreshes the page once.
- `/new-year <year>` — add a year everywhere it is needed.
- `/commit` — commit in repo style; updates readme timings and `docs/map/`.
- `/hint [rung] [day] [year]` — escalating puzzle hints, never code.
- `/optimize [rung] [day] [year]` — escalating performance hints for a working solution.
- `/rust-review [file | day year]` — idiomatic Rust, value objects, extraction to `utils/`.
- `/retro [day] [year]` — after both parts are solved: alternatives and lessons.
- `/rust <question>` — Rust/std documentation on demand (generic examples, never puzzle code).

@docs/domain.md
