use crate::{Answer, Input};

const ORDER: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];
const PRIORITY: [char; 6] = ['r', 'v', 'b', 'g', 'y', 'o'];

fn distance(from: char, to: char) -> i64 {
    let from_index = ORDER.iter().position(|&r| r == from).unwrap();
    let to_index = ORDER.iter().position(|&r| r == to).unwrap();

    let dis = to_index as i64 - from_index as i64;

    if dis > 0 {
        dis
    } else {
        dis + ORDER.len() as i64
    }
}

fn sum_distance(chars: &[char]) -> i64 {
    chars.windows(2).map(|c| distance(c[0], c[1])).sum()
}

pub fn part1(input: &Input) -> Answer {
    let input_chars: Vec<char> = input.chars(Some("r"));

    sum_distance(&input_chars).into()
}

pub fn part2(input: &Input) -> Answer {
    let mut input_chars: Vec<char> = input.chars(Some("r"));

    input_chars.sort_by_key(|c| PRIORITY.iter().position(|o| o == c).unwrap());

    sum_distance(&input_chars).into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_example() {
        assert_eq!(part1(&Input::new("obbvb")).to_string(), "16");
        assert_eq!(part1(&Input::new("roygbv")).to_string(), "11");
        assert_eq!(part1(&Input::new("vbgyor")).to_string(), "30");
        assert_eq!(part1(&Input::new("vvvvvv")).to_string(), "35");
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(&Input::new("rybryb")).to_string(), "32");
        assert_eq!(part2(&Input::new("vrvbvg")).to_string(), "33");
        assert_eq!(part2(&Input::new("groovyyoyo")).to_string(), "55");
        assert_eq!(part2(&Input::new("roygbvroygbvroygbv")).to_string(), "103");
    }
}
