use crate::prelude::*;

impl ModTool {
    pub fn regular_polygon_tool(
        &mut self,
        side_count: usize,
        scale_count: usize,
        scale_1_square_sized_scale: bool,
        rotation_degrees: impl Into<Don>,
        port_flags: PortFlags,
    ) -> ToolShapeId {
        assert!(side_count >= 3);
        let shapes = self.r#mod.shapes.get_or_insert_default();
        let tool_shape_id = shapes.len();
        let spacing = self.port_spacing;
        let shape_scale = self.shape_scale;
        let shape_id = id(&mut self.current_shape_id);
        shapes.push(Shape::new(
            shape_id,
            regular_polygon_tool(
                side_count,
                scale_count,
                scale_1_square_sized_scale,
                rotation_degrees,
                port_flags,
                spacing,
                shape_scale,
            ),
        ));
        ToolShapeId::Custom(tool_shape_id, shape_id)
    }
}

pub fn regular_polygon_tool(
    side_count: usize,
    scale_count: usize,
    scale_1_square_sized_scale: bool,
    rotation_degrees: impl Into<Don>,
    port_flags: PortFlags,
    spacing: f32,
    shape_scale: f32,
) -> Vec<Scale> {
    let rotation_degrees = rotation_degrees.into().f();
    (0..scale_count)
        .map(|i| {
            let side_length = if scale_1_square_sized_scale {
                if i == 0 {
                    shape_scale / (((side_count - 2) as f32 * PI) / side_count as f32 / 2.).tan()
                } else {
                    shape_scale * i as f32
                }
            } else {
                shape_scale * (i + 1) as f32
            };
            regular_polygon_scale(
                side_count,
                side_length,
                spacing,
                rotation_degrees,
                port_flags,
            )
        })
        .collect()
}

pub fn regular_polygon_scale(
    side_count: usize,
    side_length: impl Into<Don>,
    spacing: impl Into<Don>,
    rotation_degrees: impl Into<Don>,
    port_flags: PortFlags,
) -> Scale {
    let side_length = side_length.into().f();
    let spacing = spacing.into().f();
    let rotation_radians = rotation_degrees.into().f().to_radians() + PI / side_count as f32;
    let circumradius = side_length / 2. / (PI / side_count as f32).sin();
    let angle_step = -TAU / side_count as f32;
    Scale::new(
        (0..side_count).map(|i| {
            let (sin, cos) = (angle_step * i as f32 + rotation_radians).sin_cos();
            do2(circumradius * cos, circumradius * sin)
        }),
        (0..side_count).flat_map(|side| {
            standard_ports(side as i32, (0, 0), (side_length, 0), spacing, port_flags)
        }),
    )
}
