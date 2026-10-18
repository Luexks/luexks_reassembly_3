use crate::prelude::*;

impl ModTool {
    pub fn isotri_tool(
        &mut self,
        degrees: impl Into<Don>,
        scale_count: usize,
        point_forwards: bool,
        port_flags: PortFlags,
    ) -> ToolShapeId {
        let shapes = self.r#mod.shapes.get_or_insert_default();
        let tool_shape_id = shapes.len();
        let spacing = self.port_spacing;
        let scale = self.shape_scale;
        let shape_id = id(&mut self.current_shape_id);
        shapes.push(Shape::new(
            shape_id,
            isotri_tool(
                degrees,
                scale_count,
                point_forwards,
                port_flags,
                spacing,
                scale,
            ),
        ));
        ToolShapeId::Custom(tool_shape_id, shape_id)
    }
}

pub fn isotri_tool(
    degrees: impl Into<Don>,
    scale_count: usize,
    point_forwards: bool,
    port_flags: PortFlags,
    spacing: impl Into<Don>,
    shape_scale: impl Into<Don>,
) -> Vec<Scale> {
    let spacing = spacing.into().f();
    let shape_scale = shape_scale.into().f();
    let half_radians = degrees.into().f().to_radians() / 2.;
    let (sin, cos) = half_radians.sin_cos();
    let a = Default::default();
    (0..scale_count)
        .map(|i| {
            let length = shape_scale * (i + 1) as f32;
            let (b, c) = if point_forwards {
                (
                    (-length * cos, -length * sin),
                    (-length * cos, length * sin),
                )
            } else {
                ((length * cos, length * sin), (length * cos, -length * sin))
            };
            Scale::new(
                [a, b, c],
                [
                    standard_ports(0, a, b, spacing, port_flags),
                    standard_ports(1, b, c, spacing, port_flags),
                    standard_ports(2, c, a, spacing, port_flags),
                ]
                .into_iter()
                .flatten(),
            )
        })
        .collect()
}
