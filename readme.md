# How to run

Shortcuts (`task --list`): `task solve | input | output | example | bench | test:day | watch [D=3] [Y=2024]` — in December `D`/`Y` default to today's puzzle; `task submit P=1` asks for confirmation before sending an answer. `task watch` re-runs the day's tests on every save (one-time setup: `cargo install bacon`).

* `cargo run -- -d1 -y2024 solve` - solve puzzle for a given day and year (downloads the input first if it is missing)
* `cargo run -- -d1 -y2024 solve -a1` - solve puzzle for a given day and year and submit answer for part 1 to AoC server
* `cargo run -- -d1 -y2024 input` - download and save input for given puzzle
* `cargo run -- -d1 -y2024 output` - download and save your answers for given puzzle
* `cargo run -- -y2024 output` - download and save your answers for puzzles in given year
* `cargo run --release -- -d1 -y2024 bench --readme` - measure median run time of both parts and write stars and timings into this readme
* `cargo run -- -d1 -y2024 example` - cache the puzzle page locally and print its example blocks and emphasized values (`--refresh` re-downloads, e.g. after part 1 is solved)
* `cargo run -- --help` - more info in help

# 2026

| Day                                                            | Solved | Part 1 time (ms) | Part 2 time (ms) |
|----------------------------------------------------------------|:------:|-----------------:|-----------------:|
| [Day 1: Dusty Shed](src/solutions/year2026/day01.rs)           |   ⭐⭐   |            0.087 |            0.086 |
| [Day 2: Fulminating Farmland](src/solutions/year2026/day02.rs) |   ⭐⭐   |            0.001 |            0.005 |
| [Day 3: Foggy Forest](src/solutions/year2026/day03.rs)         |        |                - |                - |

# 2025

| Day                                                           | Solved | Part 1 time (ms) | Part 2 time (ms) |
|---------------------------------------------------------------|:------:|-----------------:|-----------------:|
| [Day 1: Secret Entrance](src/solutions/year2025/day01.rs)     |   ⭐⭐   |            0.144 |            0.114 |
| [Day 2: Gift Shop](src/solutions/year2025/day02.rs)           |   ⭐⭐   |           65.103 |           81.719 |
| [Day 3: Lobby](src/solutions/year2025/day03.rs)               |   ⭐⭐   |            0.131 |            0.133 |
| [Day 4: Printing Department](src/solutions/year2025/day04.rs) |   ⭐⭐   |            3.615 |            9.998 |
| [Day 5: Cafeteria](src/solutions/year2025/day05.rs)           |   ⭐⭐   |            0.275 |            0.469 |
| [Day 6: Trash Compactor](src/solutions/year2025/day06.rs)     |   ⭐⭐   |            0.117 |            2.577 |
| [Day 7: Laboratories](src/solutions/year2025/day07.rs)        |   ⭐⭐   |            6.711 |            5.789 |
| [Day 8: Playground](src/solutions/year2025/day08.rs)          |   ⭐⭐   |           46.993 |           44.599 |
| [Day 9: Movie Theater](src/solutions/year2025/day09.rs)       |   ⭐    |            0.387 |                - |
| [Day 10: Factory](src/solutions/year2025/day10.rs)            |   ⭐    |          606.749 |                - |
| [Day 11: Reactor](src/solutions/year2025/day11.rs)            |   ⭐⭐   |            0.524 |            0.855 |

# 2024

| Day                                                               | Solved | Part 1 time (ms) | Part 2 time (ms) |
|-------------------------------------------------------------------|:------:|-----------------:|-----------------:|
| [Day 1: Historian Hysteria](src/solutions/year2024/day01.rs)      |   ⭐⭐   |            0.221 |            0.219 |
| [Day 2: Red-Nosed Reports](src/solutions/year2024/day02.rs)       |   ⭐⭐   |            0.508 |            0.853 |
| [Day 3: Mull It Over](src/solutions/year2024/day03.rs)            |   ⭐⭐   |            1.680 |            0.959 |
| [Day 4: Ceres Search](src/solutions/year2024/day04.rs)            |   ⭐⭐   |            8.620 |            6.918 |
| [Day 5: Print Queue](src/solutions/year2024/day05.rs)             |   ⭐⭐   |            3.151 |           11.874 |
| [Day 6: Guard Gallivant](src/solutions/year2024/day06.rs)         |   ⭐⭐   |            8.738 |         3375.211 |
| [Day 7: Bridge Repair](src/solutions/year2024/day07.rs)           |   ⭐⭐   |            1.198 |          219.754 |
| [Day 8: Resonant Collinearity](src/solutions/year2024/day08.rs)   |   ⭐⭐   |            0.883 |            1.238 |
| [Day 9: Disk Fragmenter](src/solutions/year2024/day09.rs)         |   ⭐⭐   |          199.930 |           98.860 |
| [Day 10: Hoof It](src/solutions/year2024/day10.rs)                |   ⭐⭐   |            1.678 |            1.148 |
| [Day 11: Plutonian Pebbles](src/solutions/year2024/day11.rs)      |   ⭐⭐   |            0.703 |           20.972 |
| [Day 12: Garden Groups](src/solutions/year2024/day12.rs)          |   ⭐⭐   |           42.927 |           45.581 |
| [Day 13: Claw Contraption](src/solutions/year2024/day13.rs)       |   ⭐⭐   |            0.241 |            0.331 |
| [Day 14: Restroom Redoubt](src/solutions/year2024/day14.rs)       |   ⭐⭐   |            0.172 |          102.252 |
| [Day 15: Warehouse Woes](src/solutions/year2024/day15.rs)         |   ⭐⭐   |            7.226 |            9.084 |
| [Day 16: Reindeer Maze](src/solutions/year2024/day16.rs)          |   ⭐⭐   |            6.478 |           24.347 |
| [Day 17: Chronospatial Computer](src/solutions/year2024/day17.rs) |   ⭐    |            0.038 |                - |
| [Day 18: RAM Run](src/solutions/year2024/day18.rs)                |   ⭐⭐   |            2.487 |          204.885 |
| [Day 19: Linen Layout](src/solutions/year2024/day19.rs)           |   ⭐⭐   |            2.923 |           22.751 |
| [Day 20: Race Condition](src/solutions/year2024/day20.rs)         |   ⭐⭐   |            7.355 |          280.627 |
| [Day 21: Keypad Conundrum](src/solutions/year2024/day21.rs)       |   ⭐    |            0.454 |                - |
| [Day 22: Monkey Market](src/solutions/year2024/day22.rs)          |   ⭐⭐   |           16.325 |          270.527 |
| [Day 23: LAN Party](src/solutions/year2024/day23.rs)              |   ⭐⭐   |            6.823 |           10.089 |
| [Day 24: Crossed Wires](src/solutions/year2024/day24.rs)          |   ⭐    |            0.781 |                - |
| [Day 25: Code Chronicle](src/solutions/year2024/day25.rs)         |   ⭐    |            4.866 |                - |

# 2023

| Day                                                                       | Solved | Part 1 time (ms) | Part 2 time (ms) |
|---------------------------------------------------------------------------|:------:|-----------------:|-----------------:|
| [Day 1: Trebuchet?!](src/solutions/year2023/day01.rs)                     |   ⭐⭐   |            0.069 |            0.219 |
| [Day 2: Cube Conundrum](src/solutions/year2023/day02.rs)                  |   ⭐⭐   |            0.160 |            0.145 |
| [Day 3: Gear Ratios](src/solutions/year2023/day03.rs)                     |   ⭐⭐   |           11.120 |           20.960 |
| [Day 4: Scratchcards](src/solutions/year2023/day04.rs)                    |   ⭐⭐   |           68.110 |           66.000 |
| [Day 5: If You Give A Seed A Fertilizer](src/solutions/year2023/day05.rs) |   ⭐⭐   |            0.051 |            0.096 |
| [Day 6: Wait For It](src/solutions/year2023/day06.rs)                     |   ⭐⭐   |            0.003 |           24.580 |
| [Day 7: Camel Cards](src/solutions/year2023/day07.rs)                     |   ⭐⭐   |           13.560 |           58.780 |
| [Day 8: Haunted Wasteland](src/solutions/year2023/day08.rs)               |   ⭐⭐   |            0.648 |           26.230 |
| [Day 9: Mirage Maintenance](src/solutions/year2023/day09.rs)              |   ⭐⭐   |            0.517 |            0.472 |
| [Day 10: Pipe Maze](src/solutions/year2023/day10.rs)                      |   ⭐⭐   |           81.010 |           78.440 |
| [Day 11: Cosmic Expansion](src/solutions/year2023/day11.rs)               |   ⭐⭐   |           27.150 |           23.450 |
| [Day 12: Hot Springs](src/solutions/year2023/day12.rs)                    |   ⭐⭐   |            5.910 |          198.950 |
| [Day 13: Point of Incidence](src/solutions/year2023/day13.rs)             |   ⭐⭐   |            4.290 |          159.750 |
| [Day 14: Parabolic Reflector Dish](src/solutions/year2023/day14.rs)       |   ⭐⭐   |            1.500 |          206.057 |
| [Day 15: Lens Library](src/solutions/year2023/day15.rs)                   |   ⭐⭐   |            0.145 |            0.706 |
| [Day 16: The Floor Will Be Lava](src/solutions/year2023/day16.rs)         |   ⭐⭐   |           26.700 |         5789.991 |
| [Day 17: Clumsy Crucible](src/solutions/year2023/day17.rs)                |   ⭐⭐   |           89.676 |          275.979 |
| [Day 18: Lavaduct Lagoon](src/solutions/year2023/day18.rs)                |   ⭐⭐   |            0.055 |            0.076 |
| [Day 19: Aplenty](src/solutions/year2023/day19.rs)                        |   ⭐⭐   |            0.500 |            0.479 |
| [Day 20: Pulse Propagation](src/solutions/year2023/day20.rs)              |   ⭐⭐   |           12.550 |           70.650 |
| [Day 21: Step Counter](src/solutions/year2023/day21.rs)                   |   ⭐    |          300.150 |                - |
| [Day 22: Sand Slabs](src/solutions/year2023/day22.rs)                     |   ⭐⭐   |           55.959 |          135.398 |
| [Day 23: A Long Walk](src/solutions/year2023/day23.rs)                    |   ⭐⭐   |            6.987 |         6918.478 |
| [Day 24: Never Tell Me The Odds](src/solutions/year2023/day24.rs)         |   ⭐    |            2.406 |                - |
| [Day 25: Snowverload](src/solutions/year2023/day25.rs)                    |        |                - |                - |

# 2016

| Day                                                                               | Solved | Part 1 time (ms) | Part 2 time (ms) |
|-----------------------------------------------------------------------------------|:------:|-----------------:|-----------------:|
| [Day 1: No Time for a Taxicab](src/solutions/year2016/day01.rs)                   |   ⭐⭐   |            0.058 |            0.159 |
| [Day 2: Bathroom Security](src/solutions/year2016/day02.rs)                       |   ⭐⭐   |            0.095 |            0.090 |
| [Day 3: Squares With Three Sides](src/solutions/year2016/day03.rs)                |   ⭐⭐   |            0.355 |            0.343 |
| [Day 4: Security Through Obscurity](src/solutions/year2016/day04.rs)              |   ⭐⭐   |            1.675 |            0.807 |
| [Day 5: How About a Nice Game of Chess?](src/solutions/year2016/day05.rs)         |   ⭐⭐   |         1952.018 |         4701.903 |
| [Day 6: Signals and Noise](src/solutions/year2016/day06.rs)                       |   ⭐⭐   |            0.187 |            0.125 |
| [Day 7: Internet Protocol Version 7](src/solutions/year2016/day07.rs)             |   ⭐⭐   |            1.988 |            2.120 |
| [Day 8: Two-Factor Authentication](src/solutions/year2016/day08.rs)               |   ⭐⭐   |            0.121 |            0.176 |
| [Day 9: Explosives in Cyberspace](src/solutions/year2016/day09.rs)                |   ⭐⭐   |            0.142 |            0.255 |
| [Day 10: Balance Bots](src/solutions/year2016/day10.rs)                           |   ⭐⭐   |            0.420 |            2.062 |
| [Day 11: Radioisotope Thermoelectric Generators](src/solutions/year2016/day11.rs) |   ⭐⭐   |           46.466 |          146.001 |
| [Day 12: Leonardo's Monorail](src/solutions/year2016/day12.rs)                    |   ⭐⭐   |            2.684 |           64.545 |
| [Day 13: A Maze of Twisty Little Cubicles](src/solutions/year2016/day13.rs)       |   ⭐⭐   |            0.329 |            0.096 |
| [Day 14: One-Time Pad](src/solutions/year2016/day14.rs)                           |   ⭐    |          274.275 |                - |

# 2015

| Day                                                                              | Solved | Part 1 time (ms) | Part 2 time (ms) |
|----------------------------------------------------------------------------------|:------:|-----------------:|-----------------:|
| [Day 1: Not Quite Lisp](src/solutions/year2015/day01.rs)                         |   ⭐⭐   |            0.013 |            0.001 |
| [Day 2: I Was Told There Would Be No Math](src/solutions/year2015/day02.rs)      |   ⭐⭐   |            0.074 |            0.105 |
| [Day 3: Perfectly Spherical Houses in a Vacuum](src/solutions/year2015/day03.rs) |   ⭐⭐   |            0.358 |            0.373 |
| [Day 4: The Ideal Stocking Stuffer](src/solutions/year2015/day04.rs)             |   ⭐⭐   |           66.769 |         1931.428 |
| [Day 5: Doesn't He Have Intern-Elves For This?](src/solutions/year2015/day05.rs) |   ⭐⭐   |            0.261 |            0.987 |
| [Day 6: Probably a Fire Hazard](src/solutions/year2015/day06.rs)                 |   ⭐⭐   |          871.538 |          817.533 |
| [Day 7: Some Assembly Required](src/solutions/year2015/day07.rs)                 |   ⭐⭐   |            0.308 |            0.293 |
| [Day 8: Matchsticks](src/solutions/year2015/day08.rs)                            |   ⭐⭐   |            0.052 |            0.129 |
| [Day 9: All in a Single Night](src/solutions/year2015/day09.rs)                  |   ⭐⭐   |           34.320 |           34.850 |
| [Day 10: Elves Look, Elves Say](src/solutions/year2015/day10.rs)                 |   ⭐⭐   |            2.099 |           32.258 |
| [Day 11: Corporate Policy](src/solutions/year2015/day11.rs)                      |   ⭐⭐   |            0.543 |           14.384 |
| [Day 12: JSAbacusFramework.io](src/solutions/year2015/day12.rs)                  |   ⭐⭐   |            0.284 |            1.160 |
| [Day 13: Knights of the Dinner Table](src/solutions/year2015/day13.rs)           |   ⭐⭐   |            7.535 |           15.721 |
| [Day 14: Reindeer Olympics](src/solutions/year2015/day14.rs)                     |   ⭐⭐   |            0.077 |            0.742 |
| [Day 15: Science for Hungry People](src/solutions/year2015/day15.rs)             |   ⭐⭐   |           14.821 |           12.840 |
| [Day 16: Aunt Sue](src/solutions/year2015/day16.rs)                              |   ⭐⭐   |            0.492 |            0.968 |
| [Day 17: No Such Thing as Too Much](src/solutions/year2015/day17.rs)             |   ⭐⭐   |            0.833 |            1.477 |
| [Day 18: Like a GIF For Your Yard](src/solutions/year2015/day18.rs)              |   ⭐⭐   |           52.340 |           41.050 |
| [Day 19: Medicine for Rudolph](src/solutions/year2015/day19.rs)                  |   ⭐⭐   |            0.641 |            0.661 |
| [Day 20: Infinite Elves and Infinite Houses](src/solutions/year2015/day20.rs)    |   ⭐⭐   |          107.384 |           23.949 |
| [Day 21: RPG Simulator 20XX](src/solutions/year2015/day21.rs)                    |   ⭐⭐   |            0.088 |            0.013 |
| [Day 22: Wizard Simulator 20XX](src/solutions/year2015/day22.rs)                 |   ⭐⭐   |            8.632 |            2.829 |
| [Day 23: Opening the Turing Lock](src/solutions/year2015/day23.rs)               |   ⭐⭐   |            0.054 |            0.013 |
| [Day 24: It Hangs in the Balance](src/solutions/year2015/day24.rs)               |   ⭐⭐   |           49.819 |            4.048 |
| [Day 25: Let It Snow](src/solutions/year2015/day25.rs)                           |   ⭐⭐   |           93.612 |                - |
