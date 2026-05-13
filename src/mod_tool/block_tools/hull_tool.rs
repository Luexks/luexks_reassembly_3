use crate::prelude::*;

impl ModTool {
    pub fn hull_tool<'a, const N: usize, T: ToolShapeIdTrait + 'a>(
        &mut self,
        // variants: impl IntoIterator<Item = Block>,
        variants: [Block; N],
        shapes: &[&'a T],
    ) -> [usize; N] {
        let blocks = self.r#mod.blocks.get_or_insert_default();
        let mod_shapes = self.r#mod.shapes.get_or_insert_default();
        let mut variant_tool_ids = [0; N];
        variant_tool_ids[0] = blocks.len();
        let current_block_id = &mut self.current_block_id;
        let mut base_id = 0;
        let mut other_variants = variants.into_iter();
        let base = other_variants.next().unwrap();
        blocks.reserve(5000);
        blocks.push(
            base.ident(id_extends(current_block_id, &mut base_id))
                .shape(shapes[0].to_name(mod_shapes)),
        );
        hull_tool_shapes(blocks, current_block_id, base_id, shapes, mod_shapes);
        let mut extends = base_id;
        other_variants.enumerate().for_each(|(i, variant)| {
            variant_tool_ids[i + 1] = blocks.len();
            blocks.push(
                variant
                    .ident(id_extends(current_block_id, &mut extends))
                    .extends(base_id),
            );
            hull_tool_shapes(blocks, current_block_id, extends, shapes, mod_shapes);
        });
        variant_tool_ids
    }
}
pub fn hull_tool_scales(
    blocks: &mut Vec<Block>,
    current_block_id: &mut i32,
    extends: i32,
    scale_count: impl Into<usize>,
) {
    let scale_count = scale_count.into() as i32;
    if scale_count < 2 {
        return;
    }
    (2..=scale_count).for_each(|scale| {
        blocks.push(
            Block::default()
                .ident(id(current_block_id))
                .extends(extends)
                .scale(scale),
        );
    });
}
pub fn hull_tool_shapes<'a, T: ToolShapeIdTrait + 'a>(
    blocks: &mut Vec<Block>,
    current_block_id: &mut i32,
    extends: i32,
    shapes: &[&'a T],
    mod_shapes: &Shapes,
) {
    let shapes = shapes.as_ref();
    if shapes.is_empty() {
        return;
    }
    if shapes.len() == 1 {
        hull_tool_scales(
            blocks,
            current_block_id,
            extends,
            shapes[0].scale_count(mod_shapes),
        );
    }
    let mut next_extends = *current_block_id;
    hull_tool_scales(
        blocks,
        current_block_id,
        extends,
        shapes[0].scale_count(mod_shapes),
    );
    shapes[1..].iter().for_each(|shape| {
        blocks.push(
            Block::default()
                .ident(id_extends(current_block_id, &mut next_extends))
                .extends(extends)
                .shape(shape.to_name(mod_shapes)),
        );
        hull_tool_scales(
            blocks,
            current_block_id,
            next_extends,
            shape.scale_count(mod_shapes),
        );
    });
}

// impl ModTool {
//     pub fn hull_tool<'a, const N: usize, T: ToolShapeIdTrait + 'a>(
//         &mut self,
//         variants: impl IntoIterator<Item = Block>,
//         shapes: &[&'a T],
//     ) -> [usize; N] {
//         println!("1");
//         let blocks = self.r#mod.blocks.get_or_insert_default();
//         let mod_shapes = self.r#mod.shapes.get_or_insert_default();
//         let mut variant_tool_ids = [0; N];
//         variant_tool_ids[0] = blocks.len();
//         let current_block_id = &mut self.current_block_id;
//         let mut base_id = 0;
//         println!("2");
//         dbg!(std::mem::size_of_val(&variants));
//         let mut other_variants = variants.into_iter();
//         println!("3");
//         let base = other_variants.next().unwrap();
//         blocks.reserve(5000);
//         base_id = id_extends(current_block_id, &mut base_id);
//         let mut extends = base_id;
//         blocks.extend(
//             once(base.ident(base_id).shape(shapes[0].to_name(mod_shapes))).chain(hull_tool_shapes(
//                 current_block_id,
//                 base_id,
//                 shapes,
//                 mod_shapes,
//             )).chain(
//         other_variants.enumerate().flat_map(|(i, variant)| {
//             println!("{}", i);
//             // dbg!(std::mem::size_of_val(&*blocks));
//             // variant_tool_ids[i + 1] = blocks.len();
//             once(
//                 variant
//                     .ident(id_extends(current_block_id, &mut extends))
//                     .extends(base_id),
//             ).chain(
//             hull_tool_shapes(
//                 current_block_id,
//                 extends,
//                 shapes,
//                 mod_shapes,
//             ))
//         })));
//         // dbg!(std::mem::size_of_val(&other_variants));
//         variant_tool_ids
//     }
// }
// pub fn hull_tool_scales(
//     current_block_id: &mut i32,
//     extends: i32,
//     scale_count: impl Into<usize>,
// ) -> impl IntoIterator<Item = Block> {
//     let scale_count = scale_count.into() as i32;
//     if scale_count < 2 {
//         return Vec::new();
//     }
//     (2..=scale_count).map(|scale| {
//             Block::default()
//                 .ident(id(current_block_id))
//                 .extends(extends)
//                 .scale(scale)
//     })
//     .collect()
// }
// pub fn hull_tool_shapes<'a, T: ToolShapeIdTrait + 'a>(
//     current_block_id: &mut i32,
//     extends: i32,
//     shapes: &[&'a T],
//     mod_shapes: &Shapes,
// ) -> impl IntoIterator<Item = Block> {
//     let shapes = shapes.as_ref();
//     if shapes.is_empty() {
//         // return Vec::new().into();
//         return (0..0).map(|_| BLOCK).into_iter();
//     }
//     if shapes.len() == 1 {
//         return hull_tool_scales(current_block_id, extends, shapes[0].scale_count(mod_shapes));
//     }
//     let mut next_extends = id(current_block_id);
//     let mut hull_tool_shapes =
//         hull_tool_scales(current_block_id, extends, shapes[0].scale_count(mod_shapes));
//     shapes[1..].iter().for_each(|shape| {
//         hull_tool_shapes.push(
//             Block::default()
//                 .ident(id_extends(current_block_id, &mut next_extends))
//                 .extends(extends)
//                 .shape(shape.to_name(mod_shapes)),
//         );
//         hull_tool_shapes.extend(hull_tool_scales(
//             current_block_id,
//             next_extends,
//             shape.scale_count(mod_shapes),
//         ));
//     });
//     hull_tool_shapes
// }

// impl ModTool {
//     pub fn hull_tool<'a, const N: usize, T: ToolShapeIdTrait + 'a>(
//         &mut self,
//         variants: impl IntoIterator<Item = Block>,
//         shapes: &[&'a T],
//     ) -> [usize; N] {
//         println!("1");
//         let blocks = self.r#mod.blocks.get_or_insert_default();
//         let mod_shapes = self.r#mod.shapes.get_or_insert_default();
//         let mut variant_tool_ids = [0; N];
//         variant_tool_ids[0] = blocks.len();
//         let current_block_id = &mut self.current_block_id;
//         let mut base_id = 0;
//         println!("2");
//         dbg!(std::mem::size_of_val(&variants));
//         let mut other_variants = variants.into_iter();
//         println!("3");
//         let base = other_variants.next().unwrap();
//         blocks.reserve(5000);
//         blocks.push(
//             base.ident(id_extends(current_block_id, &mut base_id))
//                 .shape(shapes[0].to_name(mod_shapes)),
//         );
//         blocks.extend(hull_tool_shapes(
//             current_block_id,
//             base_id,
//             shapes,
//             mod_shapes,
//         ));
//         let mut extends = base_id;
//         dbg!(std::mem::size_of_val(&other_variants));
//         other_variants.enumerate().for_each(|(i, variant)| {
//             println!("{}", i);
//             dbg!(std::mem::size_of_val(&*blocks));
//             variant_tool_ids[i + 1] = blocks.len();
//             blocks.push(
//                 variant
//                     .ident(id_extends(current_block_id, &mut extends))
//                     .extends(base_id),
//             );
//             blocks.extend(hull_tool_shapes(
//                 current_block_id,
//                 extends,
//                 shapes,
//                 mod_shapes,
//             ));
//         });
//         variant_tool_ids
//     }
// }
// pub fn hull_tool_scales(
//     current_block_id: &mut i32,
//     extends: i32,
//     scale_count: impl Into<usize>,
// ) -> Vec<Block> {
//     let scale_count = scale_count.into() as i32;
//     if scale_count < 2 {
//         return Vec::new();
//     }
//     let mut hull_tool_scales = Vec::new();
//     (2..=scale_count).for_each(|scale| {
//         hull_tool_scales.push(
//             Block::default()
//                 .ident(id(current_block_id))
//                 .extends(extends)
//                 .scale(scale),
//         );
//     });
//     hull_tool_scales
// }
// pub fn hull_tool_shapes<'a, T: ToolShapeIdTrait + 'a>(
//     current_block_id: &mut i32,
//     extends: i32,
//     shapes: &[&'a T],
//     mod_shapes: &Shapes,
// ) -> Vec<Block> {
//     let shapes = shapes.as_ref();
//     if shapes.is_empty() {
//         return Vec::new();
//     }
//     if shapes.len() == 1 {
//         return hull_tool_scales(
//             current_block_id,
//             extends,
//             shapes[0].scale_count(mod_shapes),
//         );
//     }
//     let mut next_extends = id(current_block_id);
//     let mut hull_tool_shapes = hull_tool_scales(
//         current_block_id,
//         extends,
//         shapes[0].scale_count(mod_shapes),
//     );
//     shapes[1..].iter().for_each(|shape| {
//         hull_tool_shapes.push(
//             Block::default()
//                 .ident(id_extends(current_block_id, &mut next_extends))
//                 .extends(extends)
//                 .shape(shape.to_name(mod_shapes)),
//         );
//         hull_tool_shapes.extend(hull_tool_scales(
//             current_block_id,
//             next_extends,
//             shape.scale_count(mod_shapes),
//         ));
//     });
//     hull_tool_shapes
// }

// impl ModTool {
//     pub fn hull_tool<const N: usize, T: ToolShapeIdTrait, U: AsRef<[impl AsRef<T>]>>(
//         &mut self,
//         variants: [Block; N],
//         shapes: U,
//     ) -> [usize; N] {
//         let shapes = shapes.as_ref();
//         let blocks = self.r#mod.blocks.get_or_insert_default();
//         let mod_shapes = self.r#mod.shapes.get_or_insert_default();
//         let mut variant_tool_ids = [0; N];
//         variant_tool_ids[0] = blocks.len();
//         let current_block_id = &mut self.current_block_id;
//         let mut base_id = 0;
//         let mut other_variants = variants.into_iter();
//         let base = other_variants.next().unwrap();
//         blocks.push(
//             base.ident(id_extends(current_block_id, &mut base_id))
//                 .shape(shapes[0].as_ref().to_name(mod_shapes)),
//         );
//         blocks.extend(hull_tool_shapes(
//             current_block_id,
//             base_id,
//             shapes,
//             mod_shapes,
//         ));
//         let mut extends = base_id;
//         other_variants.enumerate().for_each(|(i, variant)| {
//             variant_tool_ids[i + 1] = blocks.len();
//             blocks.push(
//                 variant
//                     .ident(id_extends(current_block_id, &mut extends))
//                     .extends(base_id),
//             );
//             blocks.extend(hull_tool_shapes(
//                 current_block_id,
//                 extends,
//                 shapes,
//                 mod_shapes,
//             ));
//         });
//         variant_tool_ids
//     }
// }
// pub fn hull_tool_scales(
//     current_block_id: &mut i32,
//     extends: i32,
//     scale_count: impl Into<usize>,
// ) -> Vec<Block> {
//     let scale_count = scale_count.into() as i32;
//     if scale_count < 2 {
//         return Vec::new();
//     }
//     let mut hull_tool_scales = Vec::new();
//     (2..=scale_count).for_each(|scale| {
//         hull_tool_scales.push(
//             Block::default()
//                 .ident(id(current_block_id))
//                 .extends(extends)
//                 .scale(scale),
//         );
//     });
//     hull_tool_scales
// }
// pub fn hull_tool_shapes<T: ToolShapeIdTrait, U: AsRef<[impl AsRef<T>]>>(
//     current_block_id: &mut i32,
//     extends: i32,
//     shapes: U,
//     mod_shapes: &Shapes,
// ) -> Vec<Block> {
//     let shapes = shapes.as_ref();
//     if shapes.is_empty() {
//         return Vec::new();
//     }
//     if shapes.len() == 1 {
//         return hull_tool_scales(
//             current_block_id,
//             extends,
//             shapes[0].as_ref().scale_count(mod_shapes),
//         );
//     }
//     let mut next_extends = id(current_block_id);
//     let mut hull_tool_shapes = hull_tool_scales(
//         current_block_id,
//         extends,
//         shapes[0].as_ref().scale_count(mod_shapes),
//     );
//     shapes[1..].iter().for_each(|shape| {
//         let shape = shape.as_ref();
//         hull_tool_shapes.push(
//             Block::default()
//                 .ident(id_extends(current_block_id, &mut next_extends))
//                 .extends(extends)
//                 .shape(shape.to_name(mod_shapes)),
//         );
//         hull_tool_shapes.extend(hull_tool_scales(
//             current_block_id,
//             next_extends,
//             shape.scale_count(mod_shapes),
//         ));
//     });
//     hull_tool_shapes
// }
