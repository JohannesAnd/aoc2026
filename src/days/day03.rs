use crate::{Answer, Input, Vec2, v2};
use std::cmp::min;

fn is_tree(grid: &Vec<Vec<u8>>, origin: Vec2) -> bool {
    origin
        .get(grid)
        .is_some_and(|&p| p == u8::try_from('#').unwrap())
}

fn is_square(grid: &Vec<Vec<u8>>, origin: Vec2, direction: Vec2) -> bool {
    is_tree(grid, origin)
        && is_tree(grid, origin + direction)
        && is_tree(grid, origin + direction + direction.turn_right())
        && is_tree(grid, origin + direction.turn_right())
}

pub fn part1(input: &Input) -> Answer {
    let mut total = 0;

    let grid = input.grid();
    let height: i64 = grid.len().try_into().expect("couldn't get length");
    let width: i64 = grid[0].len().try_into().expect("couldn't get width");
    let min = min(width, height);

    for y in 0..height {
        for x in 0..width {
            let origin = v2(x, y);

            if !is_tree(&grid, origin) {
                continue;
            }

            for dy in 1..min {
                if is_square(&grid, origin, Vec2 { x: 0, y: dy }) {
                    total += 1;
                }
            }
        }
    }

    total.into()
}

pub fn part2(input: &Input) -> Answer {
    let mut total = 0;

    let grid = input.grid();
    let height: i64 = grid.len().try_into().expect("couldn't get length");
    let width: i64 = grid[0].len().try_into().expect("couldn't get width");

    for y in 0..height {
        for x in 0..width {
            let origin = v2(x, y);

            if !is_tree(&grid, origin) {
                continue;
            }

            for dy in 0..height - y {
                for dx in 1..width - x {
                    if is_square(&grid, origin, Vec2 { x: dx, y: dy }) {
                        total += 1;
                    }
                }
            }
        }
    }

    total.into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_example() {
        assert_eq!(part1(&Input::example(3)).to_string(), "1");
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(&Input::example(3)).to_string(), "5");
    }
}
