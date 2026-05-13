use crate::prelude::*;

#[derive(Default, Clone, Deref, DerefMut)]
pub struct Factions(pub Vec<(i32, Faction)>);
use std::fmt::*;
impl Display for Factions {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        let mut s = String::new();
        self.iter().for_each(|(id, faction)| {
            if !s.is_empty() {
                s.push('\n');
            }
            s.push_str(&tab(1));
            s.push_str(&id.to_string());
            s.push('=');
            s.push_str(&faction.to_string());
        });
        write!(f, "{}", nlbrace(s, 0))
    }
}
