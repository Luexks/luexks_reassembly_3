use crate::{mod_tool::shape_tools::rectangle_tool::rectangle_tool, prelude::*};

impl ModTool {
    pub fn grid_adapter_tool(&mut self, scale_count: usize, port_flags: PortFlags) -> ToolShapeId {
        let shape_scale = self.shape_scale;
        let spacing = self.port_spacing;
        let shapes = self.r#mod.shapes.get_or_insert_default();
        let shape_id = id(&mut self.current_shape_id);
        let tool_shape_id = shapes.len();
        shapes.push(Shape::new(
            shape_id,
            grid_adapter_tool(scale_count, port_flags, spacing, shape_scale),
        ));
        ToolShapeId::Custom(tool_shape_id, shape_id)
    }

    pub fn adapter_tool_sym(
        &mut self,
        adaption: impl AsRef<[Scale]>,
        vert_a_idx: usize,
        vert_b_idx: usize,
        port_flags: PortFlags,
    ) -> ToolShapeId {
        let shapes = self.r#mod.shapes.get_or_insert_default();
        let tool_shape_id = shapes.len();
        let spacing = self.port_spacing;
        let shape_id = id(&mut self.current_shape_id);
        shapes.push(Shape::new(
            shape_id,
            adapter_tool(adaption, vert_a_idx, vert_b_idx, port_flags, spacing),
        ));
        ToolShapeId::Custom(tool_shape_id, shape_id)
    }

    pub fn adapter_tool_asym(
        &mut self,
        adaption: impl AsRef<[Scale]>,
        vert_a_idx: usize,
        vert_b_idx: usize,
        port_flags: PortFlags,
    ) -> (ToolShapeId, ToolShapeId) {
        let shape_id = self.current_shape_id;
        let tool_shape_id = self.adapter_tool_sym(adaption, vert_a_idx, vert_b_idx, port_flags);
        let mirror_tool_shape_id = self.mirror_tool(shape_id);
        (tool_shape_id, mirror_tool_shape_id)
    }
}

pub fn adapter_tool(
    adaption: impl AsRef<[Scale]>,
    vert_a_idx: usize,
    vert_b_idx: usize,
    port_flags: PortFlags,
    spacing: impl Into<Don>,
) -> Vec<Scale> {
    let spacing = spacing.into().f();
    adaption
        .as_ref()
        .iter()
        .map_windows(|[inner, outer]| {
            let inner_a = inner.verts[vert_a_idx].clone();
            let inner_b = inner.verts[vert_b_idx].clone();
            let outer_a = outer.verts[vert_a_idx].clone();
            let outer_b = outer.verts[vert_b_idx].clone();
            Scale::new(
                [
                    outer_a.clone(),
                    outer_b.clone(),
                    inner_b.clone(),
                    inner_a.clone(),
                ],
                [
                    standard_ports(0, outer_a.clone(), outer_b.clone(), spacing, port_flags),
                    standard_ports(1, outer_b.clone(), inner_b.clone(), spacing, port_flags),
                    standard_ports(2, inner_b, inner_a.clone(), spacing, port_flags),
                    standard_ports(3, inner_a, outer_a, spacing, port_flags),
                ]
                .into_iter()
                .flatten(),
            )
        })
        .collect()
}

pub fn grid_adapter_tool(
    scale_count: usize,
    port_flags: PortFlags,
    spacing: impl Into<Don>,
    shape_scale: impl Into<Don>,
) -> Vec<Scale> {
    let spacing = spacing.into().f();
    let shape_scale = shape_scale.into().f();
    adapter_tool(
        rectangle_tool(
            (0..=scale_count)
                .map(|i| (shape_scale * (i + 1) as f32, shape_scale * (i + 1) as f32))
                .collect::<Vec<_>>(),
            10.,
        ),
        0,
        1,
        port_flags,
        spacing,
    )
}
