//! A 2D integer vector, for grid positions and the steps between them.

use std::fmt;
use std::ops::{Add, AddAssign, Mul, MulAssign, Neg, Sub, SubAssign};

/// A point or direction on a grid, in screen coordinates: `x` grows right, `y` grows down.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PartialOrd, Ord)]
pub struct Vec2 {
    pub x: i64,
    pub y: i64,
}

/// Shorthand for [`Vec2::new`].
pub const fn v2(x: i64, y: i64) -> Vec2 {
    Vec2::new(x, y)
}

impl Vec2 {
    pub const ZERO: Self = v2(0, 0);
    pub const UP: Self = v2(0, -1);
    pub const DOWN: Self = v2(0, 1);
    pub const LEFT: Self = v2(-1, 0);
    pub const RIGHT: Self = v2(1, 0);

    /// The four orthogonal directions, clockwise from up.
    pub const ORTHOGONAL: [Self; 4] = [Self::UP, Self::RIGHT, Self::DOWN, Self::LEFT];

    /// The eight surrounding directions, clockwise from up.
    pub const DIAGONAL: [Self; 8] = [
        v2(0, -1),
        v2(1, -1),
        v2(1, 0),
        v2(1, 1),
        v2(0, 1),
        v2(-1, 1),
        v2(-1, 0),
        v2(-1, -1),
    ];

    pub const fn new(x: i64, y: i64) -> Self {
        Self { x, y }
    }

    /// The four orthogonal neighbours of this point, clockwise from up.
    pub fn neighbours(self) -> impl Iterator<Item = Self> {
        Self::ORTHOGONAL.into_iter().map(move |dir| self + dir)
    }

    /// All eight surrounding neighbours of this point, clockwise from up.
    pub fn neighbours_diagonal(self) -> impl Iterator<Item = Self> {
        Self::DIAGONAL.into_iter().map(move |dir| self + dir)
    }

    /// Rotate 90° clockwise, as seen on screen.
    pub const fn turn_right(self) -> Self {
        v2(-self.y, self.x)
    }

    /// Rotate 90° counter-clockwise, as seen on screen.
    pub const fn turn_left(self) -> Self {
        v2(self.y, -self.x)
    }

    /// Rotate by `quarter_turns` steps of 90°: positive clockwise, negative
    /// counter-clockwise, as seen on screen.
    pub const fn rotate(self, quarter_turns: i64) -> Self {
        match quarter_turns.rem_euclid(4) {
            1 => self.turn_right(),
            2 => v2(-self.x, -self.y),
            3 => self.turn_left(),
            _ => self,
        }
    }

    pub const fn manhattan(self, other: Self) -> i64 {
        (self.x - other.x).abs() + (self.y - other.y).abs()
    }

    pub const fn abs(self) -> Self {
        v2(self.x.abs(), self.y.abs())
    }

    /// Each component reduced to -1, 0 or 1.
    pub const fn signum(self) -> Self {
        v2(self.x.signum(), self.y.signum())
    }

    /// Whether the point lies inside a `width` x `height` grid anchored at the origin.
    pub const fn in_bounds(self, width: i64, height: i64) -> bool {
        self.x >= 0 && self.y >= 0 && self.x < width && self.y < height
    }

    /// Index into a `grid[row][col]`, or `None` if the point is outside it.
    pub fn get<T>(self, grid: &[Vec<T>]) -> Option<&T> {
        let row = grid.get(usize::try_from(self.y).ok()?)?;
        row.get(usize::try_from(self.x).ok()?)
    }
}

impl From<(i64, i64)> for Vec2 {
    fn from((x, y): (i64, i64)) -> Self {
        v2(x, y)
    }
}

impl fmt::Display for Vec2 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}

impl Add for Vec2 {
    type Output = Self;
    fn add(self, rhs: Self) -> Self {
        v2(self.x + rhs.x, self.y + rhs.y)
    }
}

impl AddAssign for Vec2 {
    fn add_assign(&mut self, rhs: Self) {
        *self = *self + rhs;
    }
}

impl Sub for Vec2 {
    type Output = Self;
    fn sub(self, rhs: Self) -> Self {
        v2(self.x - rhs.x, self.y - rhs.y)
    }
}

impl SubAssign for Vec2 {
    fn sub_assign(&mut self, rhs: Self) {
        *self = *self - rhs;
    }
}

impl Mul<i64> for Vec2 {
    type Output = Self;
    fn mul(self, rhs: i64) -> Self {
        v2(self.x * rhs, self.y * rhs)
    }
}

impl MulAssign<i64> for Vec2 {
    fn mul_assign(&mut self, rhs: i64) {
        *self = *self * rhs;
    }
}

impl Neg for Vec2 {
    type Output = Self;
    fn neg(self) -> Self {
        v2(-self.x, -self.y)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adds_and_subtracts() {
        let mut pos = v2(2, 3);
        assert_eq!(pos + Vec2::RIGHT, v2(3, 3));
        assert_eq!(pos - v2(1, 1), v2(1, 2));
        pos += Vec2::DOWN * 4;
        assert_eq!(pos, v2(2, 7));
    }

    #[test]
    fn turns_clockwise_on_screen() {
        assert_eq!(Vec2::UP.turn_right(), Vec2::RIGHT);
        assert_eq!(Vec2::RIGHT.turn_right(), Vec2::DOWN);
        assert_eq!(Vec2::UP.turn_left(), Vec2::LEFT);
        assert_eq!(-Vec2::UP, Vec2::DOWN);
    }

    #[test]
    fn rotates_by_quarter_turns() {
        assert_eq!(Vec2::UP.rotate(0), Vec2::UP);
        assert_eq!(Vec2::UP.rotate(1), Vec2::RIGHT);
        assert_eq!(Vec2::UP.rotate(2), Vec2::DOWN);
        assert_eq!(Vec2::UP.rotate(3), Vec2::LEFT);
        assert_eq!(Vec2::UP.rotate(-1), Vec2::LEFT);
        assert_eq!(Vec2::UP.rotate(-2), Vec2::DOWN);
        assert_eq!(v2(2, 1).rotate(5), v2(2, 1).turn_right());
        assert_eq!(v2(2, 1).rotate(-4), v2(2, 1));
    }

    #[test]
    fn measures_distance() {
        assert_eq!(v2(1, 1).manhattan(v2(-2, 3)), 5);
        assert_eq!(v2(-3, 4).abs(), v2(3, 4));
        assert_eq!(v2(-3, 4).signum(), v2(-1, 1));
    }

    #[test]
    fn walks_neighbours() {
        let found: Vec<_> = v2(0, 0).neighbours().collect();
        assert_eq!(found, vec![v2(0, -1), v2(1, 0), v2(0, 1), v2(-1, 0)]);
        assert_eq!(v2(0, 0).neighbours_diagonal().count(), 8);
    }

    #[test]
    fn indexes_a_grid() {
        let grid = vec![vec![b'a', b'b'], vec![b'c', b'd']];
        assert_eq!(v2(1, 0).get(&grid), Some(&b'b'));
        assert_eq!(v2(0, 1).get(&grid), Some(&b'c'));
        assert_eq!(v2(-1, 0).get(&grid), None);
        assert_eq!(v2(2, 0).get(&grid), None);
        assert!(v2(1, 1).in_bounds(2, 2));
        assert!(!v2(2, 1).in_bounds(2, 2));
    }
}
