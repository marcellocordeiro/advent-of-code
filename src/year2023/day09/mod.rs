use itertools::Itertools;

fn parse_input(input: &str) -> Vec<Vec<i64>> {
    input
        .lines()
        .map(|line| {
            line.split_whitespace()
                .map(|n| n.parse().unwrap())
                .collect()
        })
        .collect()
}

fn extrapolate(sequence: &[i64]) -> i64 {
    let differences = sequence
        .iter()
        .tuple_windows()
        .map(|(a, b)| b - a)
        .collect::<Vec<_>>();

    if differences.iter().all(|n| *n == 0) {
        0
    } else {
        differences.last().unwrap() + extrapolate(&differences)
    }
}

pub mod part1;
pub mod part2;

#[path = "../../../inputs/year2023/day09/mod.rs"]
pub mod inputs;
