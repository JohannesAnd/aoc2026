use std::fmt;

/// A puzzle answer. Anything number- or string-like converts into it with `.into()`.
#[derive(Debug, PartialEq, Eq)]
pub struct Answer(pub String);

impl fmt::Display for Answer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

macro_rules! impl_from {
    ($($t:ty),*) => {
        $(impl From<$t> for Answer {
            fn from(value: $t) -> Self {
                Answer(value.to_string())
            }
        })*
    };
}

impl_from!(i32, i64, i128, u32, u64, u128, usize, isize, String, &str, char);
