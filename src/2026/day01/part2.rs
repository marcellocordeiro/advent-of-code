use itertools::Itertools;

use super::{counts, parse_input};

#[must_use]
pub fn result(input: &str) -> usize {
    let ids = parse_input(input);
    let counts = counts(ids);

    counts
        .into_iter()
        .sorted_by_key(|(_, value)| *value)
        .take(3)
        .map(|(key, _)| key)
        .product()
}

#[cfg(test)]
mod tests {
    use super::super::{INPUT, SAMPLE};
    use super::*;

    #[test]
    fn test_sample() {
        let result = result(SAMPLE);

        assert_eq!(result, 193050);
    }

    #[test]
    fn test_input() {
        let result = result(INPUT);

        assert_eq!(result, 102181716);
    }
}
