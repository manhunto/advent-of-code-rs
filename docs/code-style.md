# Code style

**Readability first.** New and refactored code must read like the existing solutions. A plain, obvious version beats a clever or "advanced" one. Derived from the codebase (2026-12) and the owner's feedback.

**Living document:** whenever the owner's feedback reveals a convention or preference (in a review, a correction, a "write it like this"), Claude adds it here in the same session — a short rule plus, if useful, a tiny example — and mentions that it did.

## Shape of a day

```rust
pub struct Day07;

impl Solution for Day07 {
    fn part_one(&self, input: &str) -> u64 {
        self.solve(input, Mode::Simple)
    }

    fn part_two(&self, input: &str) -> u64 {
        self.solve(input, Mode::WithConcatenation)
    }
}

impl Day07 {
    fn solve(&self, input: &str, mode: Mode) -> u64 { /* ... */ }

    fn parse(input: &str) -> Vec<Equation> { /* ... */ }
}
```

- `part_one` / `part_two` return the answer's real type (`u64`, `usize`, `String`, …): the trait says `-> impl Display` and the runner turns it into text. Tests compare the value itself (`assert_eq!(186276, Day01.part_one(EXAMPLE))`). Older days still return `String`; that is fine, no need to migrate them.
- `part_one` / `part_two` stay one-liners delegating to `self.solve(...)` (84 of 101 days have an `impl DayNN` block with helpers like `solve`, `parse`).
- The difference between parts is a **parameter with a telling name**: a number (`self.solve(input, 12)`), an **enum with descriptive variants**, or a method reference (`Self::solve_part_two`). Avoid generic closure parameters (`key: impl Fn(..) -> K`).
- **Preferred going forward:** put the per-part behaviour on the enum itself (`impl Mode { fn apply(&self, ..) }`), so `solve` reads as a list of steps: `.sorted_by(|frequency, other| order.compare(frequency, other))` instead of a `match` in the middle of `solve`.
- **Preferred going forward:** helpers that don't use `self` are associated functions (`fn parse(input: &str)`, called as `Self::parse(input)`) — the signature then says "no state" (`clippy::unused_self`). Older days use `&self` everywhere; don't rewrite them just for this.
- Stateful days use fields + `Default` (e.g. surface size, steps), with test values in tests.
- **One shared `solve`** (or a `run` returning a tuple, like 2025/day07) when the parts share setup. Parse once into the domain type and pass the part difference *after* parsing — no duplicated setup blocks, no `parse_part_one` / `parse_part_two`.
- **Domain objects carry behaviour; the day struct orchestrates.** The best days read like the puzzle statement: `SafeDial::new().apply_rotations(..).stops_at_zero()` (2025/day01), `rooms.filter(Room::is_real)` (2016/day04), named predicates combined in one place (2015/day05).
- **Functions stay short:** past ~30 lines, or with a `match` inside a `match`, split into named steps (`parse`, `step`, `is_done`, `make_turn`), so `solve` stays a list of steps.

## Types and parsing

- Domain concepts get their own `struct`/`enum` (`Machine`, `Rule`, `Block`), parsed with `impl FromStr` (20 days) or converted with `impl From` (16 days) — whenever the input has structure. Plain lists of numbers can stay `Vec<u64>`.
- `unwrap()` is fine while parsing puzzle input.
- Newtypes only when they clarify (`struct Pins(Vec<u8>)`), not by default.
- **Name the numbers:** puzzle constants and grid characters are `const`s at the top of the file (`const START: char = 'S';`, `const BUTTON_A_COST: u64 = 3;`) or fields with a `Default`, never bare literals like `20151125` or `1_000_000` in the middle of the code.
- **`type` aliases** give repeated tuples/collections a meaning (`type Workflows = HashMap<String, Workflow>;`, `type Splits = u16;`).
- No index arithmetic for splitting text (`parts[parts.len() - 2]`, `line[7..line.len()]`): use `split_once`, `strip_prefix`, `split_last`, `collect_tuple`, or `let [a, b] = …`.
- `_ => unreachable!()` is the accepted way to close a `match` on parsed puzzle text; don't add `Result` for puzzle input. Avoid `.get(i).unwrap()` where indexing or iterating works.

## Expressions

- Prefer one unbroken iterator chain over `collect` into a `mut` collection, an in-place step (`sort`), then a second chain: sort inside the chain with `sorted_by` / `sorted_by_key`.
- Iterator chains ending in `.sum()` / `.product()` (no `.to_string()`; the return type drives the turbofish).
- Common `itertools` adaptors are welcome (`counts`, `collect_tuple`, `sorted_by_key`, `tuple_windows`, `array_combinations`); rare ones only if they read better than plain code.
- `match` on an enum to show the per-variant difference explicitly.
- Names come from the domain — closure arguments and temporaries too (`|room|`, `|(number, count)|`; not `|r|`, `|(a, b)|`, `tmp`, `s`). Prefer named struct fields to `.0`/`.1` when a tuple carries meaning.

## Comments

- **No comments** in solutions as a rule; names carry the intent.
- A `///` doc comment only to explain a non-obvious algorithm (5 days do this).
- Nothing debug-only in committed code: no `println!`/`dbg!`, commented-out code, `// todo` notes or `#[expect(dead_code)]` print helpers.

## Tests

- `mod tests { use super::*; … }` with `const EXAMPLE: &str = r#"..."#;` inside the file (2023's `read_2023_example` files are legacy — don't copy). Short one-line examples given in the prose go straight into the test, one `assert_eq!` each, without a constant (2015/day03).
- Tests named `part_one_example_test` / `part_two_example_test`; extra tests named after the behaviour they check (`room_is_real_test`) or numbered (`_1`, `_2`).
- Several multi-line examples, each with its own answer: one `EXAMPLE_N` constant and one `part_one_example_N_test` per example, in page order (2026/day03). Short one-line examples stay together in one test.
- Expected value first: `assert_eq!("142", Day01.part_one(EXAMPLE));`.
- Unsolved example tests carry `#[ignore = "unsolved"]`.

## Utils (`src/utils`)

- Make types pleasant to use: `FromStr`/`From`, operator overloading (`Point + Vector`), extension traits on primitives (`Math` on `usize`) instead of loose helper functions.
- Short domain verbs (`move_in`, `rotate_cw`, `opposite`), consistent across similar types (the two grids should share method names); take slices, not `Vec`, as parameters.

## Known cleanup candidates (solved days only, via `/rust-review`)

- 2016 tests named `part_one_example` → `part_one_example_test`.
- Debug leftovers: 2024/day15, 2025/day07, 2025/day01 test notes.
- utils naming: `Grid` vs `LightGrid` method names, `get_for_point` vs `get_first_position`, `_elements_in_surface`, `Direction::rotate` with `todo!` on diagonals, `adjacent_in_directions(Vec<_>)`.

## Infrastructure code (`src/aoc`, `src/commands`)

- Commands return `anyhow::Result<()>`; errors get a `.context("…")` that tells the owner what to do.
- Pure logic (parsing, formatting) in small functions with unit tests; I/O at the edges.
