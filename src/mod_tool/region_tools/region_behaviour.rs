use crate::prelude::*;

impl ModTool {
    pub fn single_region_behaviour(&mut self) {
        self.single_region_behaviour = true;
    }
    pub fn many_region_behaviour(&mut self) {
        self.single_region_behaviour = false;
    }
}
