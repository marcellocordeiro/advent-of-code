use super::{get_match_len, parse_input};

#[must_use]
pub fn result(input: &str) -> usize {
    let barcodes = parse_input(input);

    barcodes.into_iter().map(|b| get_match_len(&b)).sum()
}

#[cfg(test)]
mod tests {
    use super::super::inputs::*;
    use super::*;

    #[test]
    fn test_sample() {
        let result = result(SAMPLE_P1);

        assert_eq!(result, 16);
    }

    #[test]
    fn test_input() {
        let result = result(INPUT);

        assert_eq!(result, 7968);
    }
}
