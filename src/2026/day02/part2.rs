use itertools::Itertools;

use super::parse_input;
use crate::year2026::day02::Waymark;

#[must_use]
pub fn result(input: &str) -> usize {
    let program = parse_input(input);

    let optimised = program.into_iter().sorted_by(|a, b| {
        if *a == Waymark::R {
            return std::cmp::Ordering::Less;
        }

        if *b == Waymark::R {
            return std::cmp::Ordering::Greater;
        }

        b.cmp(a)
    });

    let (_, total_distance) = optimised.fold((Waymark::R, 0), |(current, total_distance), next| {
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
        let samples = [
            ("vrvbvg", 33),
            ("groovyyoyo", 55),
            ("roygbvroygbvroygbv", 103),
        ];

        for (input, expected) in samples {
            let result = result(input);

            assert_eq!(result, expected);
        }
    }

    #[test]
    fn test_input() {
        let result = result(INPUT);

        assert_eq!(result, 6175);
    }
}
