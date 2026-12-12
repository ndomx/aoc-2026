use std::{io::Error, num::ParseIntError};

mod day01;
mod day02;
mod day03;
mod day04;
mod day05;
mod day06;
mod day07;
mod day08;
mod day09;
mod day10;
mod day11;

mod utils;

fn main() {
    let day = parse_day().unwrap();
    let input = read_input(day).unwrap();

    match day {
        1 => run_day(day01::part1, day01::part2, &input),
        2 => run_day(day02::part1, day02::part2, &input),
        3 => run_day(day03::part1, day03::part2, &input),
        4 => run_day(day04::part1, day04::part2, &input),
        5 => run_day(day05::part1, day05::part2, &input),
        6 => run_day(day06::part1, day06::part2, &input),
        7 => run_day(day07::part1, day07::part2, &input),
        8 => run_day(day08::part1, day08::part2, &input),
        9 => run_day(day09::part1, day09::part2, &input),
        10 => run_day(day10::part1, day10::part2, &input),
        11 => run_day(day11::part1, day11::part2, &input),
        _ => panic!("unavailable day"),
    };
}

fn parse_day() -> Result<u8, ParseIntError> {
    let args: Vec<String> = std::env::args().collect();
    args.get(1).expect("Missing day arg").parse()
}

fn read_input(day: u8) -> Result<String, Error> {
    std::fs::read_to_string(format!("inputs/day{:02}.txt", day))
}

fn run_day(part1: fn(&str) -> String, part2: fn(&str) -> String, input: &str) {
    println!("part1= {}", part1(input));
    println!("part2= {}", part2(input));
}
