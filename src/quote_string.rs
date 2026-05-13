use crate::prelude::*;

#[derive(Clone, Deref, DerefMut)]
pub enum QuoteString {
    String(String),
    Number(String),
}
use std::fmt::*;
impl Display for QuoteString {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            Self::String(s) => write!(f, "\"{}\"", s),
            Self::Number(s) => write!(f, "{}", s),
        }
    }
}
impl From<String> for QuoteString {
    fn from(value: String) -> Self {
        QuoteString::String(value)
    }
}
impl From<&str> for QuoteString {
    fn from(value: &str) -> Self {
        QuoteString::String(value.to_string())
    }
}
impl From<i32> for QuoteString {
    fn from(value: i32) -> Self {
        QuoteString::Number(value.to_string())
    }
}

// #[derive(Default, Clone, Deref, DerefMut)]
// pub struct QuoteString(String);
// use std::fmt::*;
// impl Display for QuoteString {
//     fn fmt(&self, f: &mut Formatter<'_>) -> Result {
//         write!(f, "\"{}\"", **self)
//     }
// }
// impl From<String> for QuoteString {
//     fn from(value: String) -> Self {
//         QuoteString(value)
//     }
// }
// impl From<&str> for QuoteString {
//     fn from(value: &str) -> Self {
//         QuoteString(value.to_string())
//     }
// }
