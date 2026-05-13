use crate::prelude::*;

impl ModTool {
    // pub fn variants<const N: usize>(&mut self, variants: [Block; N]) -> [usize; N] {
    pub fn variants<const N: usize>(&mut self, variants: &[Block]) -> [usize; N] {
        if variants.is_empty() {
            return [0; N];
        }
        let blocks = self.r#mod.blocks.get_or_insert_default();
        let base_tool_block_id = blocks.len();
        let current_block_id = &mut self.current_block_id;
        let base_variant_id = id(current_block_id);
        let len = variants.len();
        let mut other_variants = variants.into_iter();
        let base = other_variants.next().unwrap();
        // blocks.push(base.ident(base_variant_id));
        blocks.push(base.clone().ident(base_variant_id));
        if len == 1 {
            return [base_tool_block_id; N];
        }
        let mut tool_block_ids = [0; N];
        tool_block_ids[0] = base_tool_block_id;
        other_variants.enumerate().for_each(|(i, variant)| {
            tool_block_ids[i + 1] = blocks.len();
            // blocks.push(variant.ident(id(current_block_id)).extends(base_variant_id));
            blocks.push(
                variant
                    .clone()
                    .ident(id(current_block_id))
                    .extends(base_variant_id),
            );
        });
        tool_block_ids
    }
}
