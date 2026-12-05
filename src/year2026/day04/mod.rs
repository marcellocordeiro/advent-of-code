use std::collections::HashSet;

fn get_match_len(barcode: &[char]) -> usize {
    // The minimum length of the pattern needs to be at least
    // the number of unique chars
    let unique_count = barcode
        .iter()
        .filter_map(|c| if *c == '?' { None } else { Some(*c) })
        .collect::<HashSet<char>>()
        .len();

    if unique_count == 0 {
        return 1;
    }

    for len in unique_count..=barcode.len() {
        let mut pattern = barcode[..len].to_owned();

        // Attempt to check if the pattern repeats throughout the entire barcode
        let matches = barcode.iter().enumerate().all(|(i, &c)| {
            let wrapped_ch = &mut pattern[i % len];

            // Try to fill in the wildcard into the pattern
            if *wrapped_ch == '?' {
                *wrapped_ch = c;
            }

            // If the current char from the barcode is a wildcard,
            // or if they're equal, the pattern is still valid
            c == '?' || c == *wrapped_ch
        });

        if matches {
            return len;
        }
    }

    barcode.len()
}

fn parse_input(input: &str) -> Vec<Vec<char>> {
    input
        .trim()
        .lines()
        .map(|line| line.trim().chars().collect())
        .collect()
}

pub mod part1;
pub mod part2;

#[path = "../../../inputs/year2026/day04/mod.rs"]
pub mod inputs;
