use itertools::Itertools;

pub mod inputs {
    pub const INPUT: &str = include_str!("inputs/input.txt");
    pub const SAMPLE: &str = include_str!("inputs/sample.txt");
}

pub mod part1;
pub mod part2;

struct Machine {
    final_lights: Vec<bool>,
    wirings: Vec<Vec<usize>>,
    joltage_requirements: Vec<usize>,
}

fn parse_input(input: &str) -> Vec<Machine> {
    input
        .lines()
        .map(|line| {
            let groups = line.split_whitespace().collect_vec();

            let first = 0;
            let third = groups.len() - 1;

            let final_lights = groups[first]
                .trim_start_matches('[')
                .trim_end_matches(']')
                .bytes()
                .map(|ch| ch as char)
                .map(|ch| {
                    match ch {
                        '.' => false,
                        '#' => true,
                        ch => panic!("Invalid ch: {ch}"),
                    }
                })
                .collect();

            let wirings = groups[1..third]
                .iter()
                .map(|wiring| {
                    wiring
                        .trim_start_matches('(')
                        .trim_end_matches(')')
                        .split(',')
                        .map(|str| str.parse().unwrap())
                        .collect()
                })
                .collect();

            let joltage_requirements = groups[third]
                .trim_start_matches('{')
                .trim_end_matches('}')
                .split(',')
                .map(|str| str.parse().unwrap())
                .collect();

            Machine {
                final_lights,
                wirings,
                joltage_requirements,
            }
        })
        .collect()
}
