use std::fmt::Write;

pub mod inputs {
    pub const INPUT: &str = include_str!("inputs/input.txt");
}

pub mod part1;
pub mod part2;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
#[repr(usize)]
enum Waymark {
    R = 0, // Red
    O = 1, // Orange
    Y = 2, // Yellow
    G = 3, // Green
    B = 4, // Blue
    V = 5, // Violet
}

impl Waymark {
    fn all_cases() -> &'static [Self; 6] {
        &[Self::R, Self::O, Self::Y, Self::G, Self::B, Self::V]
    }

    fn distance_to(self, next: Self) -> usize {
        let len = Self::all_cases().len();

        let current_value = self as usize;
        let next_value = next as usize;

        let diff = next_value.abs_diff(current_value);

        if next_value > current_value {
            diff
        } else {
            len - diff
        }
    }
}

impl std::fmt::Display for Waymark {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let ch = match self {
            Self::R => 'r',
            Self::O => 'o',
            Self::Y => 'y',
            Self::G => 'g',
            Self::B => 'b',
            Self::V => 'v',
        };

        f.write_char(ch)
    }
}

impl TryFrom<char> for Waymark {
    type Error = String;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        Ok(match value {
            'r' => Self::R,
            'o' => Self::O,
            'y' => Self::Y,
            'g' => Self::G,
            'b' => Self::B,
            'v' => Self::V,

            c => return Err(format!("invalid waymark: {c}")),
        })
    }
}

fn parse_input(input: &str) -> Vec<Waymark> {
    input
        .trim()
        .chars()
        .map(|c| Waymark::try_from(c).unwrap())
        .collect()
}

// roygbv
