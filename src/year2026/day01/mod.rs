use std::collections::HashMap;

fn parse_input(input: &str) -> Vec<usize> {
    input.lines().map(|id| id.parse().unwrap()).collect()
}

fn counts(ids: Vec<usize>) -> HashMap<usize, usize> {
    let mut result = HashMap::new();

    for id in ids {
        *result.entry(id).or_default() += 1;
    }

    result
}

pub mod part1;
pub mod part2;

#[path = "../../../inputs/year2026/day01/mod.rs"]
pub mod inputs;
