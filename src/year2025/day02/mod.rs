fn parse_input(input: &str) -> Vec<(usize, usize)> {
    input
        .split(',')
        .map(|range| {
            let (a, b) = range.split_once('-').unwrap();

            (a.trim().parse().unwrap(), b.trim().parse().unwrap())
        })
        .collect()
}

pub mod part1;
pub mod part2;

#[path = "../../../inputs/year2025/day02/mod.rs"]
pub mod inputs;
