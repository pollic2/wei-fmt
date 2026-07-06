use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WeiError {
    Empty,
    Negative,
    InvalidDigit { index: usize },
    Overflow,
}

impl fmt::Display for WeiError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => write!(f, "wei value is empty"),
            Self::Negative => write!(f, "wei value cannot be negative"),
            Self::InvalidDigit { index } => write!(f, "invalid digit at byte {}", index),
            Self::Overflow => write!(f, "wei value exceeds u128 range"),
        }
    }
}

impl std::error::Error for WeiError {}
