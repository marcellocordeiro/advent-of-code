struct Database {
    ranges: Vec<(usize, usize)>,
    available_ids: Vec<usize>,
}

fn parse_input(input: &str) -> Database {
    let (ranges, available_ids) = input.split_once("\n\n").unwrap();

    let ranges = ranges
        .lines()
        .map(|line| {
            let (a, b) = line.split_once('-').unwrap();
            let (a, b) = (a.parse().unwrap(), b.parse().unwrap());

            (a, b)
        })
        .collect();

    let available_ids = available_ids
        .lines()
        .map(|id| id.parse().unwrap())
        .collect();

    Database {
        ranges,
        available_ids,
    }
}

pub mod part1;
pub mod part2;

#[path = "../../../inputs/year2025/day05/mod.rs"]
pub mod inputs;
