use std::collections::HashSet;

use itertools::{Itertools, repeat_n};

use super::{Display, parse_input};

#[must_use]
pub fn result(input: &str) -> usize {
    let buttons = parse_input(input);

    let mut results = HashSet::new();

    // 3 is fine because [bksp, bksp, x] == [x]
    repeat_n(buttons.iter(), 3)
        .multi_cartesian_product()
        .for_each(|seq| {
            let mut display = Display::new();

            for button in seq {
                display.press_button(*button);
            }

            results.insert(display.to_value());
        });

    results.into_iter().sum::<u32>() as usize
}

#[cfg(test)]
mod tests {
    use super::super::inputs::*;
    use super::*;

    #[test]
    fn test_sample() {
        let result = result(SAMPLE);

        assert_eq!(result, 4268);
    }

    #[test]
    fn test_input() {
        let result = result(INPUT);

        assert_eq!(result, 22644);
    }
}
