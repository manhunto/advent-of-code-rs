---
name: optimize
description: Give one discreet, escalating performance hint for an already working Advent of Code solution. Measures first. Never code.
argument-hint: "[rung 1-4] [day] [year]"
disable-model-invocation: true
---

# Optimize

Arguments: `$ARGUMENTS` — optional rung (1–4), day and year (infer from the conversation if
missing; ask if unclear).

## Precondition

The part must already be solved (✅ in `cargo run --release -- -dN -yYYYY solve`). If not,
say so and suggest `/hint` instead.

## Measure first

Run `cargo run --release -- -dN -yYYYY bench`. Read the code. Find where the time goes by
reasoning about complexity. Never edit the owner's code to measure it (it may hold
uncommitted work); if you need instrumentation, ask first and suggest what the owner could time.

## The ladder

Exactly **one rung** per invocation or per "dalej" / "next" in this conversation.

1. **Hotspot** — the region of the code where the time goes ("Most of the time is inside the
   loop that builds `visited`").
2. **Question** — about complexity or data structure choice there ("How many times is
   `contains` called, and what does each call cost?").
3. **Prior art** — a util from `docs/map/utils.md` or a past day from `docs/map/*.md` that
   solved a similar cost problem.
4. **Technique** — the name of the technique or structure (e.g. "memoization", "bitset").

Rules: no code, no diffs, no rewritten functions. 1–3 sentences, then state the rung and what
the next rung would reveal. Answer in the owner's language.
