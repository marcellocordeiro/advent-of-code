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
                for y2 in y1..grid.height {
                    let v2 = Point::new(x2, y2);

                    if !grid[v2] {
                        continue;
                    }

                    let diff = v2 - v1;
                    let rotated = Point::new(-diff.y, diff.x);

                    let rest = [v1, v2].map(|v| v + rotated);

                    if rest.into_iter().all(|p| grid.contains_point(p) && grid[p]) {
                        square_count += 1;
                    }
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
    fn test_sample_1_square1() {
        for (i, sample) in [SAMPLE_P2_0, SAMPLE_P2_1, SAMPLE_P2_2, SAMPLE_P2_3]
            .into_iter()
            .enumerate()
        {
            let result = result(sample);
            assert_eq!(result, 1, "failed in sample #{i}");
        }
    }

    #[test]
    fn test_sample_6_squares() {
        for (i, sample) in [SAMPLE_P2_4, SAMPLE_P2_5].into_iter().enumerate() {
            let result = result(sample);
            assert_eq!(result, 6, "failed in sample #{}", i + 4);
        }
    }

    #[test]
    fn test_sample_5_squares() {
        let result = result(SAMPLE_P2_6);

        assert_eq!(result, 5, "failed in sample #8");
    }

    #[test]
    fn test_sample_196_squares() {
        let result = result(SAMPLE_P2_7);

        assert_eq!(result, 196, "failed in sample #9");
    }

    #[test]
    fn test_input() {
        let result = result(INPUT);

        assert_eq!(result, 1785);
    }
}
