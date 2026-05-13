use crate::prelude::*;

impl ModTool {
    pub fn region(&mut self, region: Region) {
        let tool_region = self.r#mod.regions.get_or_insert_default();
        if self.single_region_behaviour {
            *tool_region = region;
        } else {
            tool_region.subregions.get_or_insert_default().push(region);
        }
    }
}
