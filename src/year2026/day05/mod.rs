#[derive(Debug, Clone)]
struct Display(String);

impl Display {
    fn new() -> Self {
        Self(String::from("0"))
    }

    fn from(value: u32) -> Self {
        Self(format!("{value}"))
    }

    fn press_button(&mut self, button: Button) {
        match button {
            Button::Append(ch) => {
                if self.0 == "0" {
                    self.0 = String::from(ch);
                } else {
                    self.0.push(ch);
                }
            }

            Button::Multiply(x) => {
                let value = self.to_value();
                self.0 = format!("{}", value * x);
            }

            Button::Divide(x) => {
                let value = self.to_value();
                self.0 = format!("{}", value / x);
            }

            Button::Replace { from, to } => {
                self.0 = self.0.replace(from, &to.to_string());
            }

            Button::ToOctal => {
                let value = self.to_value();
                self.0 = format!("{value:o}");
            }

            Button::Backspace => {
                self.0.pop();

                if self.0.is_empty() {
                    *self = Self::new();
                }
            }
        }
    }

    fn to_value(&self) -> u32 {
        self.0.parse().unwrap()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Button {
    Append(char),
    Multiply(u32),
    Divide(u32),
    Replace { from: char, to: char },
    ToOctal,
    Backspace,
}

impl Button {
    fn from_str(raw: &str) -> Self {
        let raw = raw.trim_matches(['[', ']']);
        if raw == "bksp" {
            return Self::Backspace;
        }

        if raw == "oct" {
            return Self::ToOctal;
        }

        if raw.contains("->") {
            let (from, to) = raw
                .split_once("->")
                .map(|(a, b)| {
                    assert!([a, b].iter().all(|v| v.len() == 1));

                    (a.chars().next().unwrap(), b.chars().next().unwrap())
                })
                .unwrap();

            return Self::Replace { from, to };
        }

        if let Some(value) = raw.strip_prefix('*') {
            return Self::Multiply(value.parse().unwrap());
        }

        if let Some(value) = raw.strip_prefix('/') {
            return Self::Divide(value.parse().unwrap());
        }

        let value = raw.parse().unwrap();
        Self::Append(value)
    }
}

fn parse_input(input: &str) -> Vec<Button> {
    input.split_whitespace().map(Button::from_str).collect()
}

pub mod part1;
pub mod part2;

#[path = "../../../inputs/year2026/day05/mod.rs"]
pub mod inputs;
