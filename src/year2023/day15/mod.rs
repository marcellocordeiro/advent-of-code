fn hash(value: &str) -> u8 {
    value
        .chars()
        .fold(0_u8, |acc, ch| acc.wrapping_add(ch as u8).wrapping_mul(17))
}

fn parse_input(input: &str) -> Vec<&str> {
    input.trim().split(',').collect()
}

pub mod part1;
pub mod part2;

#[path = "../../../inputs/year2023/day15/mod.rs"]
pub mod inputs;
