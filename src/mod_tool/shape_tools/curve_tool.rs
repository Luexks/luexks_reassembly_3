use crate::prelude::*;

impl ModTool {
    pub fn curve_tool_sym(
        &mut self,
        segment_count: usize,
        scale_count: usize,
        negative: bool,
        port_flags: PortFlags,
    ) -> ToolShapeId {
        let shapes = self.r#mod.shapes.get_or_insert_default();
        let tool_shape_id = shapes.len();
        let spacing = self.port_spacing;
        let scale = self.shape_scale;
        let shape_id = id(&mut self.current_shape_id);
        shapes.push(Shape::new(
            shape_id,
            curve_tool_sym(
                segment_count,
                scale_count,
                negative,
                port_flags,
                spacing,
                scale,
            ),
        ));
        ToolShapeId::Custom(tool_shape_id, shape_id)
    }
    pub fn curve_segment_tool(
        &mut self,
        segment_count: usize,
        scale_count: usize,
        isotri: bool,
        port_flags: PortFlags,
    ) -> ToolShapeId {
        let shapes = self.r#mod.shapes.get_or_insert_default();
        let tool_shape_id = shapes.len();
        let spacing = self.port_spacing;
        let scale = self.shape_scale;
        let shape_id = id(&mut self.current_shape_id);
        shapes.push(Shape::new(
            shape_id,
            curve_segment_tool(
                segment_count,
                scale_count,
                isotri,
                port_flags,
                spacing,
                scale,
            ),
        ));
        ToolShapeId::Custom(tool_shape_id, shape_id)
    }
}

pub fn curve_tool_sym(
    segment_count: usize,
    scale_count: usize,
    negative: bool,
    port_flags: PortFlags,
    spacing: impl Into<Don>,
    shape_scale: impl Into<Don>,
) -> Vec<Scale> {
    let spacing = spacing.into().f();
    let shape_scale = shape_scale.into().f();
    let angle_step = -FRAC_PI_2 / segment_count as f32;
    let corner_top = do2(FRAC_1_SQRT_2, FRAC_1_SQRT_2);
    let corner_bottom = do2(FRAC_1_SQRT_2, -FRAC_1_SQRT_2);
    (0..scale_count)
        .map(|i| {
            let mut verts = Vec::with_capacity(2 + segment_count);
            let length = shape_scale * (i + 1) as f32;
            verts.push(Default::default());
            verts.push(corner_top.clone() * length);
            verts.extend((0..segment_count - 1).map(|i| {
                let (sin, cos) = (FRAC_PI_4 + angle_step * (1 + i) as f32).sin_cos();
                do2(
                    if negative {
                        -length * cos + SQRT_2 * length
                    } else {
                        length * cos
                    },
                    length * sin,
                )
            }));
            verts.push(corner_bottom.clone() * length);
            let ports = verts.to_standard_ports(spacing, port_flags);
            Scale::new(verts, ports)
        })
        .collect()
}

pub fn curve_segment_tool(
    segment_count: usize,
    scale_count: usize,
    isotri: bool,
    port_flags: PortFlags,
    spacing: impl Into<Don>,
    shape_scale: impl Into<Don>,
) -> Vec<Scale> {
    let spacing = spacing.into().f();
    let shape_scale = shape_scale.into().f();
    let degrees = 90. / segment_count as f32;
    let mut scales = Vec::with_capacity(scale_count);
    let scales_left = if isotri {
        scales.extend(isotri_tool(
            degrees,
            1,
            false,
            port_flags,
            spacing,
            shape_scale,
        ));
        scale_count - 1
    } else {
        scale_count
    };
    let half_radians = degrees.to_radians() / 2.;
    let (sin, cos) = half_radians.sin_cos();
    scales.extend((0..scales_left).map(|i| {
        let distance_short = shape_scale * (i + 1) as f32;
        let distance_long = shape_scale * (i + 2) as f32;
        let verts = [
            (-distance_long * cos, -distance_long * sin),
            (-distance_long * cos, distance_long * sin),
            (-distance_short * cos, distance_short * sin),
            (-distance_short * cos, -distance_short * sin),
        ];
        let ports = verts.to_standard_ports(spacing, port_flags);
        Scale::new(verts, ports)
    }));
    scales
}
