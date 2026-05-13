use crate::prelude::*;

impl ModTool {
    pub fn rhom_tool(
        &mut self,
        ratio_a: impl Into<Don>,
        ratio_b: impl Into<Don>,
        ratio_a_forwards: bool,
        scale_count: usize,
        port_flags: PortFlags,
    ) -> ToolShapeId {
        let shapes = self.r#mod.shapes.get_or_insert_default();
        let tool_shape_id = shapes.len();
        let spacing = self.port_spacing;
        let shape_scale = self.shape_scale;
        let shape_id = id(&mut self.current_shape_id);
        shapes.push(Shape::new(
            shape_id,
            rhom_tool(
                ratio_a,
                ratio_b,
                ratio_a_forwards,
                scale_count,
                port_flags,
                shape_scale,
                spacing,
            ),
        ));
        ToolShapeId::Custom(tool_shape_id, shape_id)
    }
}

pub fn rhom_tool(
    ratio_a: impl Into<Don>,
    ratio_b: impl Into<Don>,
    ratio_a_forwards: bool,
    scale_count: usize,
    port_flags: PortFlags,
    shape_scale: impl Into<Don>,
    spacing: impl Into<Don>,
) -> Vec<Scale> {
    let spacing = spacing.into().f();
    let scale = shape_scale.into().f();
    let (ratio_a, ratio_b) = if ratio_a_forwards {
        (ratio_a.into().f(), ratio_b.into().f())
    } else {
        (ratio_b.into().f(), ratio_a.into().f())
    };
    let ratio_sum = ratio_a + ratio_b;
    let angle_a = PI * ratio_a / ratio_sum;
    let angle_b = PI * ratio_b / ratio_sum;
    let half_height = angle_b.cos().abs() * scale;
    let half_width = angle_a.sin().abs() * scale;

    (0..scale_count)
        .map(|i| {
            let half_height = half_height * (i + 1) as f32;
            let half_width = half_width * (i + 1) as f32;
            let a = (0., -half_height);
            let b = (-half_width, 0.);
            let c = (0., half_height);
            let d = (half_width, 0.);
            Scale::new(
                [a, b, c, d],
                [
                    standard_ports(0, a, b, spacing, port_flags),
                    standard_ports(1, a, b, spacing, port_flags),
                    standard_ports(2, a, b, spacing, port_flags),
                    standard_ports(3, a, b, spacing, port_flags),
                ]
                .into_iter()
                .flatten(),
            )
        })
        .collect()
}
