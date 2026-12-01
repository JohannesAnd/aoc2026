use crate::{Answer, Input};

pub fn part1(input: &Input) -> Answer {
    let mut total = 0;
    for _line in input.lines() {
        total += 0;
    }
    total.into()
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

    const EXAMPLE: &str = "\
";

    #[test]
    #[ignore = "fill in the example"]
    fn part1_example() {
        assert_eq!(part1(&Input::new(EXAMPLE)).to_string(), "0");
    }

    #[test]
    #[ignore = "fill in the example"]
    fn part2_example() {
        assert_eq!(part2(&Input::new(EXAMPLE)).to_string(), "0");
    }
}
