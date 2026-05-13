use crate::prelude::*;

impl ModTool {
    pub fn parallelogram_tool<T: Into<Don> + Clone, V: AsRef<[(T, T)]>>(
        &mut self,
        ratio_a: impl Into<Don>,
        ratio_b: impl Into<Don>,
        v: V,
        port_flags: PortFlags,
    ) -> (ToolShapeId, ToolShapeId) {
        let shapes = self.r#mod.shapes.get_or_insert_default();
        let tool_shape_id = shapes.len();
        let spacing = self.port_spacing;
        let shape_id = id(&mut self.current_shape_id);
        shapes.push(Shape::new(
            shape_id,
            parallelogram_tool(ratio_a, ratio_b, v, port_flags, spacing),
        ));
        let mirror_tool_shape_id = self.mirror_tool(shape_id);
        (
            ToolShapeId::Custom(tool_shape_id, shape_id),
            mirror_tool_shape_id,
        )
    }
}

pub fn parallelogram_tool<T: Into<Don> + Clone, V: AsRef<[(T, T)]>>(
    ratio_a: impl Into<Don>,
    ratio_b: impl Into<Don>,
    v: V,
    port_flags: PortFlags,
    spacing: impl Into<Don>,
) -> Vec<Scale> {
    let spacing = spacing.into().f();
    let ratio_a = ratio_a.into().f();
    let ratio_b = ratio_b.into().f();
    let ratio_sum = ratio_a + ratio_b;
    let angle_a = PI * ratio_a / ratio_sum;

    v.as_ref()
        .iter()
        .map(|(x, y)| {
            let x = x.clone().into().f() / 2.;
            let y = y.clone().into().f() / 2.;
            let (sin, cos) = angle_a.sin_cos();
            let x_offset = y * cos;
            let y_offset = y * sin;
            let a = (-x + x_offset, -y_offset);
            let b = (-x - x_offset, y_offset);
            let c = (x - x_offset, y_offset);
            let d = (x + x_offset, -y_offset);
            Scale::new(
                [a, b, c, d],
                [
                    standard_ports(0, a, b, spacing, port_flags),
                    standard_ports(1, b, c, spacing, port_flags),
                    standard_ports(2, a, b, spacing, port_flags),
                    standard_ports(3, b, c, spacing, port_flags),
                ]
                .into_iter()
                .flatten(),
            )
        })
        .collect()
}
