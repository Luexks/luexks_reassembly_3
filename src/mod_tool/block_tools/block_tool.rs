use crate::prelude::*;

impl ModTool {
    pub fn block(&mut self, block: Block) -> usize {
        let blocks = self.r#mod.blocks.get_or_insert_default();
        let tool_block_id = blocks.len();
        let current_block_id = &mut self.current_block_id;
        blocks.push(block.ident(id(current_block_id)));
        tool_block_id
    }
}
