use crate::prelude::*;

impl ModTool {
    pub fn extends(&mut self, extends: usize, block: Block) -> usize {
        let blocks = self.r#mod.blocks.get_or_insert_default();
        let extends = extends.to_id(blocks);
        self.block(block.extends(extends))
    }
    pub fn variants_extends<const N: usize>(
        &mut self,
        extends: usize,
        mut variants: [Block; N],
        // mut variants: Vec<Block>,
    ) -> [usize; N] {
        let blocks = self.r#mod.blocks.get_or_insert_default();
        variants[0].extends = Some(extends.to_id(blocks));
        self.variants(&variants)
    }
    pub fn scaled_variants_extends<const N: usize>(
        &mut self,
        extends: usize,
        mut variants: [Block; N],
        // mut variants: Vec<Block>,
    ) -> [usize; N] {
        let blocks = self.r#mod.blocks.get_or_insert_default();
        variants[0].extends = Some(extends.to_id(blocks));
        let mut scale = 1 + variants[0].scale.unwrap_or(1);
        variants[1..].iter_mut().for_each(|variant| {
            variant.scale = Some(id(&mut scale));
        });
        self.variants(&variants)
    }
}
