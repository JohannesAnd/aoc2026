//! Loading puzzle input and convenient ways to iterate over it.

use std::fs;
use std::path::PathBuf;
use std::str::FromStr;

/// The raw text of a puzzle input, with helpers for the common shapes AoC inputs take.
pub struct Input {
    text: String,
}

impl Input {
    /// Read the real puzzle input from `inputs/dayXX.txt`.
    pub fn load(day: u32) -> std::io::Result<Self> {
        read(inputs_dir().join(format!("day{day:02}.txt")))
    }

    /// Read the example input from `inputs/examples/dayXX.txt`. Panics if it's missing.
    pub fn example(day: u32) -> Self {
        read_example(format!("day{day:02}.txt"))
    }

    /// Read an extra example from `inputs/examples/dayXX-N.txt`, for puzzles where
    /// part 2 (or a second test) uses a different example. Panics if it's missing.
    pub fn example_n(day: u32, n: u32) -> Self {
        read_example(format!("day{day:02}-{n}.txt"))
    }

    /// Build an input from a string (handy for example inputs in tests).
    pub fn new(text: impl Into<String>) -> Self {
        Self { text: text.into() }
    }

    /// The whole input with trailing whitespace trimmed.
    pub fn raw(&self) -> &str {
        self.text.trim_end()
    }

    /// Iterate over each line.
    pub fn lines(&self) -> impl Iterator<Item = &str> {
        self.raw().lines()
    }

    /// Iterate over each line, parsed into `T`. Panics on a line that fails to parse.
    pub fn parsed_lines<T>(&self) -> impl Iterator<Item = T>
    where
        T: FromStr,
        T::Err: std::fmt::Debug,
    {
        self.lines()
            .map(|line| line.trim().parse().expect("failed to parse line"))
    }

    /// The input as a list of chars, optionally starting with `prefix`.
    pub fn chars(&self, prefix: Option<&str>) -> Vec<char> {
        prefix.unwrap_or("").chars().chain(self.raw().chars()).collect()
    }

    /// Iterate over blank-line separated blocks, each yielding its lines.
    pub fn blocks(&self) -> impl Iterator<Item = std::str::Lines<'_>> {
        self.raw().split("\n\n").map(str::lines)
    }

    /// Iterate over every integer in the input (handles negatives), ignoring other text.
    pub fn numbers(&self) -> impl Iterator<Item = i64> {
        numbers(self.raw())
    }

    /// Iterate over each line as a list of the integers it contains.
    pub fn number_lines(&self) -> impl Iterator<Item = Vec<i64>> {
        self.lines().map(|line| numbers(line).collect())
    }

    /// The input as a 2D grid of bytes, indexed `grid[row][col]`.
    pub fn grid(&self) -> Vec<Vec<u8>> {
        self.lines().map(|line| line.bytes().collect()).collect()
    }

    /// Iterate over every grid cell as `(row, col, byte)`.
    pub fn cells(&self) -> impl Iterator<Item = (usize, usize, u8)> {
        self.lines().enumerate().flat_map(|(row, line)| {
            line.bytes()
                .enumerate()
                .map(move |(col, byte)| (row, col, byte))
        })
    }
}

fn inputs_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("inputs")
}

fn read(path: PathBuf) -> std::io::Result<Input> {
    Ok(Input::new(fs::read_to_string(path)?))
}

fn read_example(file_name: String) -> Input {
    let path = inputs_dir().join("examples").join(file_name);
    read(path.clone()).unwrap_or_else(|err| panic!("could not read {}: {err}", path.display()))
}

/// Extract every integer from a string.
pub fn numbers(s: &str) -> impl Iterator<Item = i64> {
    let bytes = s.as_bytes();
    let mut i = 0;
    std::iter::from_fn(move || {
        while i < bytes.len() {
            let negative = bytes[i] == b'-' && bytes.get(i + 1).is_some_and(u8::is_ascii_digit);
            if bytes[i].is_ascii_digit() || negative {
                let start = i;
                i += 1;
                while i < bytes.len() && bytes[i].is_ascii_digit() {
                    i += 1;
                }
                return Some(s[start..i].parse().unwrap());
            }
            i += 1;
        }
        None
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_numbers() {
        let found: Vec<_> = numbers("x=12, y=-3 and 4-5").collect();
        assert_eq!(found, vec![12, -3, 4, -5]);
    }

    #[test]
    fn splits_blocks() {
        let input = Input::new("a\nb\n\nc\n");
        let blocks: Vec<Vec<_>> = input.blocks().map(Iterator::collect).collect();
        assert_eq!(blocks, vec![vec!["a", "b"], vec!["c"]]);
    }

    #[test]
    fn chars_with_optional_prefix() {
        let input = Input::new("ab\n");
        assert_eq!(input.chars(None), vec!['a', 'b']);
        assert_eq!(input.chars(Some("r")), vec!['r', 'a', 'b']);
    }
}
