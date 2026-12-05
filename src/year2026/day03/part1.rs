use super::parse_input;
use crate::common::point::Point;

// TODO: further restrict the loops so we don't waste too many bounds checks

#[must_use]
pub fn result(input: &str) -> usize {
    let grid = parse_input(input);

    let mut square_count = 0;

    for y1 in 0..(grid.height - 1) {
        for x1 in 0..(grid.width - 1) {
            let v1 = Point::new(x1, y1);

            if !grid[v1] {
                continue;
            }

            for x2 in (x1 + 1)..grid.width {
                let v2 = Point::new(x2, y1);

                if !grid[v2] {
                    continue;
                }

                let offset = x2 - x1;

                let rest = [v1, v2].map(|v| v + Point::new(0, offset));

                if rest.into_iter().all(|p| grid.contains_point(p) && grid[p]) {
                    square_count += 1;
                }
            }
        }
    }

    square_count
}

#[cfg(test)]
mod tests {
    use super::super::inputs::*;
    use super::*;

    #[test]
    fn test_sample_4_squares() {
        for (i, sample) in [SAMPLE_0, SAMPLE_1, SAMPLE_2, SAMPLE_3]
            .into_iter()
            .enumerate()
        {
            let result = result(sample);
            assert_eq!(result, 1, "failed in sample #{i}");
        }
    }

    #[test]
    fn test_sample_2_squares() {
        for (i, sample) in [SAMPLE_4, SAMPLE_5, SAMPLE_6, SAMPLE_7]
            .into_iter()
            .enumerate()
        {
            let result = result(sample);
            assert_eq!(result, 2, "failed in sample #{}", i + 4);
        }
    }

    #[test]
    fn test_sample_5_squares() {
        let result = result(SAMPLE_8);

        assert_eq!(result, 5, "failed in sample #8");
    }

    #[test]
    fn test_sample_30_squares() {
        let result = result(SAMPLE_9);

        assert_eq!(result, 30, "failed in sample #9");
    }

    #[test]
    fn test_input() {
        let result = result(INPUT);

        assert_eq!(result, 384);
    }
}
