use crate::prelude::*;

#[derive(Default, Clone, Deref, DerefMut)]
pub struct Subregions(pub Vec<Region>);
use std::fmt::*;
impl Display for Subregions {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        let mut s = String::new();
        self.iter().for_each(|subregion| {
            s.push('\n');
            s.push_str(&subregion.to_string());
        });
        if !self.is_empty() {
            s.push('\n');
        }
        write!(f, "{}", nlbrace(s, 2))
    }
}
