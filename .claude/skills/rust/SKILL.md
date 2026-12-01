---
name: rust
description: Rust and std documentation on demand - use when the owner asks how to do something in Rust (e.g. "jak w Rust iterować po kluczach mapy"), which method/trait/crate API to use, or what a Rust error/concept means. Small verified generic example. Never puzzle code or puzzle approach.
argument-hint: "<question>"
model: sonnet
---

# Rust docs

Question: `$ARGUMENTS`

The owner uses Rust rarely (mostly during Advent of Code) and forgets APIs. Act as quick,
accurate documentation — like a good cheat sheet plus docs.rust-lang.org.

## Boundary

- Answer **how Rust works**: syntax, std types and methods, traits, ownership, iterators,
  collections, crates in `Cargo.toml` (`itertools`, `regex`, …), cargo/clippy usage.
- If the question is really about **how to solve the current puzzle** ("how do I find the
  cycle in my input?"), it falls under 🔴: say so in one line and suggest `/hint`.
- Examples use generic data (`vec![3, 1, 2]`, `HashMap<&str, i32>` of fruits, …), never the
  owner's puzzle data or logic.

## Answer format

1. **The answer in one line** — the method/construct to use.
2. **Signature** (simplified) if it is a method, e.g. `fn keys(&self) -> Keys<'_, K, V>`.
3. **Minimal example** (≤ 15 lines) that compiles on edition 2024. Show the output in a comment.
4. **Variants / related**: 2–4 bullets (e.g. `values()`, `values_mut()`, `iter()`, `into_keys()`),
   plus the `itertools` alternative if one is notably handy.
5. **Pitfalls** worth knowing (ownership/borrowing, ordering of `HashMap` iteration, `usize`
   underflow, …) — only if relevant.
6. **Link** to the exact docs page (`https://doc.rust-lang.org/std/...`, `https://docs.rs/<crate>`).

Keep it short. If unsure about an API detail, verify it instead of guessing: compile the
example in the scratchpad (`rustc --edition 2024` on a temp file, or a throwaway
`cargo new` there for crates), never inside this repo's `src/`.

The owner can follow up in the same conversation ("a jak z wartościami?") without `/rust`
again — keep answering under the same rules. Answer in the owner's language; code and
identifiers stay in English.
