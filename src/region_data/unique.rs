use crate::prelude::*;

#[derive(Default, Clone, Deref, DerefMut)]
pub struct Unique(pub Vec<Vec<QuoteString>>);
use std::fmt::*;
impl Display for Unique {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        let mut s = String::new();
        self.iter().for_each(|item| {
            s.push('{');
            item.iter().for_each(|ship| {
                s.push('\n');
                s.push_str(&ship.to_string());
            });
            if !item.is_empty() {
                s.push('\n');
            }
            s.push('}');
        });
        if !self.is_empty() {
            s.push('\n');
        }
        write!(f, "{}", nlbrace(s, 1))
    }
}
