use std::collections::HashSet;

use super::{Display, parse_input};

#[must_use]
pub fn result(input: &str) -> usize {
    let buttons = parse_input(input);

    let mut results = HashSet::from([0]);

    loop {
        let mut new_values = HashSet::new();

        for display_value in &results {
            let display = Display::from(*display_value);

            for button in &buttons {
                let mut new_display = display.clone();
                new_display.press_button(*button);

                let value = new_display.to_value();

                if value <= 9999 {
                    new_values.insert(value);
                }
            }
        }

        let mut has_inserted = false;
        for new_value in new_values {
            has_inserted |= results.insert(new_value);
        }

        if !has_inserted {
            break;
        }
    }

    results.into_iter().sum::<u32>() as usize
}

#[cfg(test)]
mod tests {
    use super::super::inputs::*;
    use super::*;

    #[test]
    fn test_sample() {
        let result = result(SAMPLE);

        assert_eq!(result, 35332647);
    }

    #[test]
    fn test_input() {
        let result = result(INPUT);

        assert_eq!(result, 39659180);
    }
}
