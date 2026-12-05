use itertools::Itertools;

#[allow(dead_code)]
struct Hailstone {
    position: (isize, isize, isize),
    velocity: (isize, isize, isize),
}

fn parse_input(input: &str) -> Vec<Hailstone> {
    input
        .lines()
        .map(|line| {
            let (position, velocity) = line
                .split_once(" @ ")
                .map(|(a, b)| (a.trim(), b.trim()))
                .unwrap();

            let position = position
                .split(", ")
                .map(|p| p.trim().parse().unwrap())
                .collect_tuple()
                .unwrap();

            let velocity = velocity
                .split(", ")
                .map(|v| v.trim().parse().unwrap())
                .collect_tuple()
                .unwrap();

            Hailstone { position, velocity }
        })
        .collect_vec()
}

pub mod part1;
pub mod part2;

#[path = "../../../inputs/year2023/day24/mod.rs"]
pub mod inputs;
