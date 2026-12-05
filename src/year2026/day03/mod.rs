use crate::common::grid::Grid;

fn parse_input(input: &str) -> Grid<bool> {
    let grid = input
        .lines()
        .map(|line| line.chars().map(|c| c == '#').collect::<Vec<_>>())
        .collect::<Vec<_>>();

    Grid::from(grid)
}

pub mod part1;
pub mod part2;

#[path = "../../../inputs/year2026/day03/mod.rs"]
pub mod inputs;
