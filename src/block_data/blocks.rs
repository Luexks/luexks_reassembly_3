use crate::prelude::*;

#[derive(Default, Clone, Deref, DerefMut)]
pub struct Blocks(Vec<Block>);
use std::fmt::*;
impl Display for Blocks {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        let mut s = String::new();
        self.0.iter().for_each(|block| {
            s.push('\n');
            s.push_str(&block.to_string());
        });
        if !s.is_empty() {
            s.push('\n');
        }
        write!(f, "{}", brace(s))
    }
}
