---
name: hint
description: Give one discreet, escalating hint for an Advent of Code puzzle the owner is solving. Never code, never pseudo-code.
argument-hint: "[rung 1-4] [day] [year]"
disable-model-invocation: true
---

# Hint

Arguments: `$ARGUMENTS` — optional rung (1–4), day and year. Without a day, infer it from the
conversation or the most recently changed `src/solutions/yearYYYY/dayNN.rs`; ask if unclear.

## Gather context (silently)

- The puzzle: `resources/YYYY/puzzles/NN.html`. If missing, run `cargo run -- -dN -yYYYY example`;
  if the owner is on part 2 and the file has no part 2, add `--refresh`.
- The owner's current code for that day and anything they said about their approach.
- For rung 3 only: `docs/map/utils.md` and `docs/map/*.md`.

## The ladder

Give **exactly one rung** per invocation, or per follow-up "dalej" / "next" in this
conversation. Start at rung 1 unless a rung is given or the conversation already reached one.

1. **Question** — a guiding question that points the owner's attention without naming anything
   ("What happens to the state after the 1000th step?").
2. **Area** — the aspect of the problem to think about ("Look at what repeats in the input").
3. **Prior art** — a fitting module from `src/utils/` or a past day solved in a similar spirit
   ("Your `graphs::dijkstra` covers half of this", "2023 day 14 had the same shape").
4. **Technique** — the name of the technique or data structure, without explaining how to apply it.

Rules:
- Never write code, pseudo-code, or step-by-step algorithms. Never reveal the answer.
- Never say whether the owner's current approach is right, unless that is the rung's content.
- Keep it to 1–3 sentences. Then say which rung this was and what the next rung would reveal
  ("Next: area. Say 'dalej' if you want it.").
- Answer in the owner's language.
