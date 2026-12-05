fn parse_input(input: &str) -> Vec<i32> {
    input
        .lines()
        .map(|line| {
            let (direction, times) = line.split_at(1);
            let times = times.parse::<i32>().unwrap();

            match direction {
                "L" => -times,
                "R" => times,
                _ => panic!("Invalid direction: {direction}"),
            }
        })
        .collect()
}

pub mod part1;
pub mod part2;

#[path = "../../../inputs/year2025/day01/mod.rs"]
pub mod inputs;
