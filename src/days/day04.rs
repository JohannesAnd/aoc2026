use crate::{Answer, Input};

fn can_produce(colors: &[char], size: usize) -> bool {
    for s in 0..size {
        let mut candidate: Option<char> = None;

        for p in (s..colors.len()).step_by(size) {
            let color = colors[p];

            if color == '?' {
                continue;
            }

            match candidate {
                None => candidate = Some(color),
                Some(c) if c != color => return false,
                Some(_) => {}
            }
        }
    }

    true
}

fn get_number(colors: &[char]) -> usize {
    let mut size = 1;

    loop {
        if can_produce(colors, size) {
            return size;
        }

        size += 1;
    }
}

pub fn part1(input: &Input) -> Answer {
    let mut total = 0;
    for line in input.lines() {
        total += get_number(&line.chars().collect::<Vec<_>>());
    }
    total.into()
}

pub fn part2(input: &Input) -> Answer {
    let colors: Vec<char> = input.lines().flat_map(|l| l.chars()).collect();

    get_number(&colors).into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_example() {
        assert_eq!(part1(&Input::example(4)).to_string(), "16");
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(&Input::example(4)).to_string(), "29");
    }
}
