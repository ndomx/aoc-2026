<div align="center">

# 🎄 Advent of Code 2026 🎄

My solutions to [Advent of Code 2026](https://adventofcode.com/2026), written in Rust 🦀

[![Rust](https://img.shields.io/badge/Rust-2024_edition-orange?logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![Advent of Code](https://img.shields.io/badge/Advent_of_Code-2026-ffff66?labelColor=0f0f23)](https://adventofcode.com/2026)
[![Update README ⭐](https://github.com/ndomx-mig/aoc-2026/actions/workflows/readme-stars.yml/badge.svg)](https://github.com/ndomx-mig/aoc-2026/actions/workflows/readme-stars.yml)

</div>

## ⭐ Progress

The table below is updated automatically every few hours by
[advent-readme-stars](https://github.com/k2bd/advent-readme-stars).

<!--- advent_readme_stars table --->
## 2026 Results

| Day | Part 1 | Part 2 |
| :---: | :---: | :---: |
| [Day 1](https://adventofcode.com/2026/day/1) | ⭐ | ⭐ |
| [Day 2](https://adventofcode.com/2026/day/2) | ⭐ | ⭐ |
| [Day 3](https://adventofcode.com/2026/day/3) | ⭐ | ⭐ |
| [Day 4](https://adventofcode.com/2026/day/4) | ⭐ |   |
| [Day 5](https://adventofcode.com/2026/day/5) | ⭐ | ⭐ |
| [Day 6](https://adventofcode.com/2026/day/6) | ⭐ |   |
| [Day 7](https://adventofcode.com/2026/day/7) | ⭐ |   |
| [Day 8](https://adventofcode.com/2026/day/8) | ⭐ |   |
| [Day 9](https://adventofcode.com/2026/day/9) | ⭐ |   |
| [Day 10](https://adventofcode.com/2026/day/10) | ⭐ |   |
| [Day 11](https://adventofcode.com/2026/day/11) | ⭐ |   |
<!--- advent_readme_stars table --->

## 🚀 Running

Each day takes its puzzle input from `inputs/dayXX.txt` and prints both parts:

```bash
cargo run --release -- 1
```

Run the example-based tests for every day:

```bash
cargo test
```

Or just one day:

```bash
cargo test day02
```

## 🗂️ Layout

```
.
├── inputs/
│   ├── day01.txt          # puzzle inputs
│   └── examples/          # example inputs from the puzzle text
└── src/
    ├── main.rs            # CLI: picks the day and runs part1 / part2
    ├── day01/mod.rs
    └── day02/mod.rs
```

Every day is a module exposing two functions with the same signature:

```rust
pub fn part1(input: &str) -> String;
pub fn part2(input: &str) -> String;
```

### Adding a new day

1. Create `src/dayXX/mod.rs` with `part1` and `part2`.
2. Register it in `src/main.rs` (`mod dayXX;` and a `match` arm).
3. Drop the puzzle input in `inputs/dayXX.txt`.
