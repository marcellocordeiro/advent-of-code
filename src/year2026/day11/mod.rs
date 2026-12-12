#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Expr {
    Add(i64),
    AddIfLessThan(i64, i64),
    AddIfGreaterThan(i64, i64),

    Sub(i64),
    SubIfLessThan(i64, i64),
    SubIfGreaterThan(i64, i64),
}

impl Expr {
    fn apply(self, acc: i64) -> i64 {
        match self {
            Self::Add(x) => acc + x,
            Self::AddIfLessThan(x, y) => {
                if acc < y {
                    acc + x
                } else {
                    acc
                }
            }
            Self::AddIfGreaterThan(x, y) => {
                if acc > y {
                    acc + x
                } else {
                    acc
                }
            }
            Self::Sub(x) => x - acc,
            Self::SubIfLessThan(x, y) => {
                if acc < y {
                    x - acc
                } else {
                    acc
                }
            }
            Self::SubIfGreaterThan(x, y) => {
                if acc > y {
                    x - acc
                } else {
                    acc
                }
            }
        }
    }

    fn from_str(raw: &str) -> Self {
        let tokens = raw.split_ascii_whitespace().collect::<Vec<_>>();

        // There are only two kinds of instructions:
        // 1. acc = acc + X
        // 2. acc = X - acc
        //
        // Optionally, with
        // 1. ... if acc < Y
        // 2. ... if acc > Y
        match tokens[..] {
            ["acc", "+", x] => Self::Add(parse_int(x)),
            ["acc", "+", x, .., "<", y] => Self::AddIfLessThan(parse_int(x), parse_int(y)),
            ["acc", "+", x, .., ">", y] => Self::AddIfGreaterThan(parse_int(x), parse_int(y)),
            [x, "-", "acc"] => Self::Sub(parse_int(x)),
            [x, "-", "acc", .., "<", y] => Self::SubIfLessThan(parse_int(x), parse_int(y)),
            [x, "-", "acc", .., ">", y] => Self::SubIfGreaterThan(parse_int(x), parse_int(y)),

            _ => unreachable!("invalid expression: {raw}"),
        }
    }
}

fn parse_int(x: &str) -> i64 {
    let x = x.parse().unwrap();
    assert!(x != i64::MIN && x != i64::MAX); // To avoid using optionals for part 2
    x
}

fn parse_input(input: &str) -> Vec<Expr> {
    input
        .lines()
        .map(|line| {
            let prefix_stripped = line.strip_prefix("acc = ").unwrap();

            Expr::from_str(prefix_stripped)
        })
        .collect()
}

pub mod part1;
// pub mod part2;

#[path = "../../../inputs/year2026/day11/mod.rs"]
pub mod inputs;
