use crate::prelude::*;

pub trait ToolBlockId {
    fn to_block<'a>(&self, blocks: &'a Blocks) -> &'a Block;
    fn to_id(&self, blocks: &Blocks) -> i32;
}
impl ToolBlockId for i32 {
    fn to_block<'a>(&self, blocks: &'a Blocks) -> &'a Block {
        blocks
            .iter()
            .find(|block| {
                if let Some(ident) = block.ident {
                    ident == *self
                } else {
                    false
                }
            })
            .expect("Block not defined")
    }
    fn to_id(&self, blocks: &Blocks) -> i32 {
        self.to_block(blocks).ident.expect("Block id not defined")
    }
}
impl ToolBlockId for usize {
    fn to_block<'a>(&self, blocks: &'a Blocks) -> &'a Block {
        blocks.get(*self).expect("Block not defined")
    }
    fn to_id(&self, blocks: &Blocks) -> i32 {
        self.to_block(blocks).ident.expect("Block id not defined")
    }
}
