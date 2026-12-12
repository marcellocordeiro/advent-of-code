use super::parse_input;

#[must_use]
pub fn result(input: &str) -> i64 {
    let instructions = parse_input(input);

    instructions.into_iter().fold(2026, |acc, x| x.apply(acc))
}

#[cfg(test)]
mod tests {
    use super::super::inputs::*;
    use super::*;

    #[test]
    fn test_sample() {
        let result = result(SAMPLE);

        assert_eq!(result, 3545);
    }

    #[test]
    fn test_input() {
        let result = result(INPUT);

        assert_eq!(result, 10899657);
    }
}
