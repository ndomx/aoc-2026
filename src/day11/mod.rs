use crate::day11::operations::OpLine;

mod operations;

pub fn part1(input: &str) -> String {
    let operations: Vec<OpLine> = input.lines().map(OpLine::from_line).collect();

    let mut next = 2026i64;
    for op in operations {
        next = op.evaluate(next);
    }

    next.to_string()
}

pub fn part2(_input: &str) -> String {
    String::new()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = include_str!("../../inputs/examples/day11.txt");

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), "3545");
    }
}
