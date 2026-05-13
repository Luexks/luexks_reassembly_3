use crate::prelude::*;

impl ModTool {
    pub fn faction(&mut self, id: i32, faction: Faction) {
        let factions = self.r#mod.factions.get_or_insert_default();
        factions.push((id, faction));
    }
}
