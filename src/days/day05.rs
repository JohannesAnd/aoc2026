use crate::{Answer, Input};
use std::collections::HashSet;
use std::str::FromStr;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Button {
    Append(char),
    Multiply(i64),
    Divide(i64),
    Replace(char, char),
    Octal,
    Backspace,
}

impl FromStr for Button {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let s = s.trim_matches(['[', ']']);
        Ok(match s.as_bytes() {
            b"bksp" => Button::Backspace,
            b"oct" => Button::Octal,
            [b'*', ..] => Button::Multiply(s[1..].parse().map_err(|_| s.to_string())?),
            [b'/', ..] => Button::Divide(s[1..].parse().map_err(|_| s.to_string())?),
            [a, b'-', b'>', b] => Button::Replace(char::from(*a), char::from(*b)),
            [d] if d.is_ascii_digit() => Button::Append(char::from(*d)),
            _ => return Err(s.to_string()),
        })
    }
}

#[derive(Clone)]
struct Calc {
    digits: Vec<char>,
}

impl Calc {
    /// Method — takes `self`, called as `calc.press(b)`.
    fn press(&self, button: &Button) -> Calc {
        let mut digits = self.digits.clone();
        match button {
            Button::Backspace => {
                digits.pop();
            }
            Button::Append(element) => {
                if digits.len() == 1 && digits[0] == '0' {
                    digits = vec![*element];
                } else {
                    digits.push(*element);
                }
            }
            Button::Multiply(amount) => {
                digits = (self.get_number() * amount).to_string().chars().collect();
            }
            Button::Divide(amount) => {
                digits = (self.get_number() / amount).to_string().chars().collect();
            }
            Button::Replace(element, replacement) => {
                for d in digits.iter_mut() {
                    if *d == *element {
                        *d = *replacement;
                    }
                }
            }
            Button::Octal => {
                digits = format!("{:o}", self.get_number()).chars().collect();
            }
        }
        Calc { digits }
    }

    fn get_number(&self) -> i64 {
        if self.digits.is_empty() {
            return 0;
        }

        self.digits
            .iter()
            .collect::<String>()
            .parse::<i64>()
            .unwrap()
    }

    fn new() -> Calc {
        Calc { digits: vec!['0'] }
    }
}

fn get_combinations(
    buttons: &[Button],
    max_press_count: usize,
    value: &Calc,
    press_count: usize,
) -> Vec<Calc> {
    if press_count == max_press_count {
        return vec![value.clone()];
    }

    buttons
        .iter()
        .flat_map(|b| get_combinations(buttons, max_press_count, &value.press(b), press_count + 1))
        .collect()
}

pub fn part1(input: &Input) -> Answer {
    let buttons: Vec<Button> = input
        .raw()
        .split_whitespace()
        .map(|t| t.parse().unwrap())
        .collect();

    get_combinations(&buttons, 3, &Calc::new(), 0)
        .iter()
        .map(|c| c.get_number())
        .collect::<HashSet<i64>>()
        .iter()
        .sum::<i64>()
        .into()
}

pub fn part2(input: &Input) -> Answer {
    let mut total = 0;
    for _line in input.lines() {
        total += 0;
    }
    total.into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_example() {
        assert_eq!(part1(&Input::example(5)).to_string(), "4268");
    }

    #[test]
    #[ignore = "add inputs/examples/day05.txt and the expected answer"]
    fn part2_example() {
        assert_eq!(part2(&Input::example(5)).to_string(), "0");
    }
}
