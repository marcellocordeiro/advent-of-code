use std::collections::HashMap;

pub mod inputs {
    pub const INPUT: &str = include_str!("inputs/input.txt");
    pub const SAMPLE: &str = include_str!("inputs/sample.txt");
}

pub mod part1;
pub mod part2;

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
