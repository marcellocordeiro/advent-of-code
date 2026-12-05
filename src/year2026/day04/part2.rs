use super::parse_input;
use crate::year2026::day04::get_match_len;

#[must_use]
pub fn result(input: &str) -> usize {
    let barcodes = parse_input(input);

    get_match_len(&barcodes.into_iter().flatten().collect::<Vec<_>>())
}

#[cfg(test)]
mod tests {
    use super::super::inputs::*;
    use super::*;

    #[test]
    fn test_sample() {
        let result = result(SAMPLE_P2);

        assert_eq!(result, 16);
    }

    #[test]
    fn test_input() {
        let result = result(INPUT);

        assert_eq!(result, 1978);
    }
}
