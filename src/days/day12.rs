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

    #[test]
    #[ignore = "add inputs/examples/day12.txt and the expected answer"]
    fn part1_example() {
        assert_eq!(part1(&Input::example(12)).to_string(), "0");
    }

    #[test]
    #[ignore = "add inputs/examples/day12.txt and the expected answer"]
    fn part2_example() {
        assert_eq!(part2(&Input::example(12)).to_string(), "0");
    }
}
