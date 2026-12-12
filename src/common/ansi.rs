use std::fmt::Display;

// https://en.wikipedia.org/wiki/ANSI_escape_code
pub const RESET: &str = "\x1b[0m";
pub const BOLD: &str = "\x1b[1m";
pub const RED: &str = "\x1b[31m";
pub const GREEN: &str = "\x1b[32m";
pub const YELLOW: &str = "\x1b[33m";
pub const BLUE: &str = "\x1b[94m";

pub struct ColoredString<T: Display> {
    value: T,
    color_code: &'static str,
}

pub trait Colorize: Sized + Display {
    fn red(self) -> ColoredString<Self>;
}

impl Colorize for &str {
    fn red(self) -> ColoredString<Self> {
        ColoredString {
            value: self,
            color_code: RED,
        }
    }
}

impl<T: Display> Display for ColoredString<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.color_code)?;
        self.value.fmt(f)?;
        f.write_str(RESET)
    }
}
