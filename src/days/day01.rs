use crate::{Answer, Input};
use std::collections::HashMap;

fn by_frequency(input: &Input) -> Vec<i64> {
    let mut counts: HashMap<i64, usize> = HashMap::new();

    for id in input.numbers() {
        *counts.entry(id).or_insert(0) += 1;
    }

    let mut sorted: Vec<(i64, usize)> = counts.into_iter().collect();

    sorted.sort_by_key(|&(_, count)| count);
    sorted.into_iter().map(|(n, _)| n).collect()
}

pub fn part1(input: &Input) -> Answer {
    by_frequency(input)
        .into_iter()
        .rev()
        .take(3)
        .product::<i64>()
        .into()
}

pub fn part2(input: &Input) -> Answer {
    by_frequency(input)
        .into_iter()
        .take(3)
        .product::<i64>()
        .into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_example() {
        assert_eq!(part1(&Input::example(1)).to_string(), "186276");
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(&Input::example(1)).to_string(), "193050");
    }
}
