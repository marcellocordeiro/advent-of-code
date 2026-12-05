#[path = "2026"]
pub mod year2026 {
    pub mod day01;
    pub mod day02;
    pub mod day03;
    pub mod day04;
    pub mod day05;
}

#[path = "2025"]
pub mod year2025 {
    pub mod day01;
    pub mod day02;
    pub mod day03;
    pub mod day04;
    pub mod day05;
    pub mod day06;
    pub mod day07;
    pub mod day08;
    pub mod day09;
}

#[path = "2024"]
pub mod year2024 {
    pub mod day01;
    pub mod day02;
    pub mod day03;
    pub mod day04;
    pub mod day05;
    pub mod day06;
    pub mod day07;
    pub mod day08;
    pub mod day09;
    pub mod day10;
    pub mod day11;
}

#[path = "2023"]
pub mod year2023 {
    pub mod day01;
    pub mod day02;
    pub mod day03;
    pub mod day04;
    pub mod day05;
    pub mod day06;
    pub mod day07;
    pub mod day08;
    pub mod day09;
    pub mod day10;
    pub mod day11;
    pub mod day12;
    pub mod day13;
    pub mod day14;
    pub mod day15;
    pub mod day16;
    pub mod day17;
    pub mod day18;
    pub mod day19;
    pub mod day20;
    pub mod day21;
    pub mod day22;
    pub mod day23;
    pub mod day24;
    pub mod day25;
}

pub mod common;

// Keeping it here but unfortunately rustfmt fails to format anything because it can't detect any modules
/*
solutions!([
    ("2026", [day01, day02,]),
    (
        "2025",
        [
            day01, day02, day03, day04, day05, day06, day07, day08, day09,
            // day10,
        ]
    ),
    (
        "2024",
        [
            day01, day02, day03, day04, day05, day06, day07, day08, day09, day10, day11,
        ]
    ),
    (
        "2023",
        [
            day01, day02, day03, day04, day05, day06, day07, day08, day09, day10, day11, day12,
            day13, day14, day15, day16, day17, day18, day19, day20, day21, day22, day23, day24,
            day25,
        ]
    ),
]);

#[macro_export]
macro_rules! solutions {
    ([
        $( ($year:literal, [$($day:ident),* $(,)?]) ),* $(,)?
    ]) => {
        $(
            paste::paste! {
                #[path = $year]
                pub mod [<year $year>] {
                    $(pub mod $day;)*
                }
            }
        )*
    };
}
*/
