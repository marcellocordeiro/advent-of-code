use crate::common::grid::Grid;

fn parse_input(input: &str) -> Grid<i32> {
    let raw = input
        .lines()
        .map(|line| {
            line.chars()
                .map(|ch| ch.to_digit(10).unwrap() as i32)
                .collect()
        })
        .collect();

    Grid::from(raw)
}

pub mod part1;
pub mod part2;

#[path = "../../../inputs/year2024/day10/mod.rs"]
pub mod inputs;
