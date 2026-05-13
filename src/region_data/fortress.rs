use crate::prelude::*;

#[derive(Default, Clone, Deref, DerefMut)]
pub struct Fortress(pub Vec<QuoteString>);
use std::fmt::*;
impl Display for Fortress {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        let mut s = String::new();
        self.iter().for_each(|ship| {
            s.push('\n');
            s.push_str(&ship.to_string());
        });
        if !self.is_empty() {
            s.push('\n');
        }
        write!(f, "{}", nlbrace(s, 1))
    }
}
