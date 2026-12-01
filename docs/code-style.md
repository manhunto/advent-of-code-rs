# Code style

**Readability first.** New and refactored code must read like the existing solutions. A plain,
obvious version beats a clever or "advanced" one. Derived from the codebase (2026-12) and the
owner's feedback.

**Living document:** whenever the owner's feedback reveals a convention or preference (in a
review, a correction, a "write it like this"), Claude adds it here in the same session — a short
rule plus, if useful, a tiny example — and mentions that it did.

## Shape of a day

```rust
pub struct Day07;

impl Solution for Day07 {
    fn part_one(&self, input: &str) -> String {
        self.solve(input, Mode::Simple)
    }

    fn part_two(&self, input: &str) -> String {
        self.solve(input, Mode::WithConcatenation)
    }
}

impl Day07 {
    fn solve(&self, input: &str, mode: Mode) -> String { /* ... */ }

    fn parse(input: &str) -> Vec<Equation> { /* ... */ }
}
```

- `part_one` / `part_two` stay one-liners delegating to `self.solve(...)` (84 of 101 days have an
  `impl DayNN` block with helpers like `solve`, `parse`).
- The difference between parts is a **parameter with a telling name**: a number (`self.solve(input, 12)`),
  an **enum with descriptive variants**, or a method reference (`Self::solve_part_two`).
  Avoid generic closure parameters (`key: impl Fn(..) -> K`).
- **Preferred going forward:** put the per-part behaviour on the enum itself
  (`impl Mode { fn apply(&self, ..) }`), so `solve` reads as a list of steps:
  `order.sort(&mut frequencies);` instead of a `match` in the middle of `solve`.
- **Preferred going forward:** helpers that don't use `self` are associated functions
  (`fn parse(input: &str)`, called as `Self::parse(input)`) — the signature then says "no state"
  (`clippy::unused_self`). Older days use `&self` everywhere; don't rewrite them just for this.
- Stateful days use fields + `Default` (e.g. surface size, steps), with test values in tests.

## Types and parsing

- Domain concepts get their own `struct`/`enum` (`Machine`, `Rule`, `Block`), parsed with
  `impl FromStr` (20 days) or converted with `impl From` (16 days) — whenever the input has
  structure. Plain lists of numbers can stay `Vec<u64>`.
- `unwrap()` is fine while parsing puzzle input.
- Newtypes only when they clarify (`struct Pins(Vec<u8>)`), not by default.

## Expressions

- Iterator chains ending in `.sum::<T>().to_string()` / `.product::<T>().to_string()`.
- Common `itertools` adaptors are welcome (`counts`, `collect_tuple`, `sorted_by_key`,
  `tuple_windows`, `array_combinations`); rare ones only if they read better than plain code.
- `match` on an enum to show the per-variant difference explicitly.
- Descriptive closure arguments (`|(number, count)|`, not `|(a, b)|`).

## Comments

- **No comments** in solutions as a rule; names carry the intent.
- A `///` doc comment only to explain a non-obvious algorithm (5 days do this).

## Tests

- `const EXAMPLE: &str = r#"..."#;` and tests named `part_one_example_test` / `part_two_example_test`.
- Unsolved example tests carry `#[ignore = "unsolved"]`.

## Infrastructure code (`src/aoc`, `src/commands`)

- Commands return `anyhow::Result<()>`; errors get a `.context("…")` that tells the owner what to do.
- Pure logic (parsing, formatting) in small functions with unit tests; I/O at the edges.
