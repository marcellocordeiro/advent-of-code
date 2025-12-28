use super::parse_input;

#[must_use]
pub fn result(input: &str) -> usize {
    _ = parse_input(input);

    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::{INPUT, SAMPLE};

    #[test]
    fn test_sample() {
        let result = result(SAMPLE);

        assert_eq!(result, 0);
    }

    #[test]
    fn test_input() {
        let result = result(INPUT);

        assert_eq!(result, 0);
    }
}
