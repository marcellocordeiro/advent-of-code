use crate::common::grid::Grid;

fn parse_input(input: &str) -> Grid<char> {
    Grid::from(input.lines().map(|line| line.chars().collect()).collect())
}

pub mod part1;
pub mod part2;

#[path = "../../../inputs/year2024/day04/mod.rs"]
pub mod inputs;
