use super::parse_input;
use crate::year2026::day02::Waymark;

#[must_use]
pub fn result(input: &str) -> usize {
    let program = parse_input(input);

    let (_, total_distance) = program
        .into_iter()
        .fold((Waymark::R, 0), |(current, total_distance), next| {
            (next, total_distance + current.distance_to(next))
        });

    total_distance
}

#[cfg(test)]
mod tests {
    use super::super::inputs::*;
    use super::*;

    #[test]
    fn samples() {
        let samples = [("roygbv", 11), ("vbgyor", 30), ("vvvvvv", 35)];

        for (input, expected) in samples {
            let result = result(input);

            assert_eq!(result, expected);
        }
    }

    #[test]
    fn test_input() {
        let result = result(INPUT);

        assert_eq!(result, 3769);
    }
}
