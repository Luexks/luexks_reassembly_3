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
    pub fn curve_tool_asym<T: Into<Don> + Clone>(
        &mut self,
        v: impl AsRef<[(T, T)]>,
        segment_count: usize,
        negative: bool,
        port_flags: PortFlags,
    ) -> (ToolShapeId, ToolShapeId) {
        let shapes = self.r#mod.shapes.get_or_insert_default();
        let tool_shape_id = shapes.len();
        let spacing = self.port_spacing;
        let current_shape_id: &mut i32 = &mut self.current_shape_id;
        let shape_id = id(current_shape_id);
        shapes.push(Shape::new(
            shape_id,
            curve_tool_asym(
                v,
                segment_count,
                port_flags,
                negative,
                spacing,
            ),
        ));
        let mirror_shape_id = id(current_shape_id);
        let mirror_tool_shape_id = shapes.len();
        shapes.push(Shape::mirror(mirror_shape_id, shape_id));
        (
            ToolShapeId::Custom(tool_shape_id, shape_id),
            ToolShapeId::Custom(mirror_tool_shape_id, mirror_shape_id),
        )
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
            true,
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

pub fn curve_double_segment_tool(
    segment_count: usize,
    scale_count: usize,
    port_flags: PortFlags,
    spacing: impl Into<Don>,
    shape_scale: impl Into<Don>,
) -> Vec<Scale> {
    let spacing = spacing.into().f();
    let shape_scale = shape_scale.into().f();
    let degrees = 90. / segment_count as f32;
    let mut scales = Vec::with_capacity(scale_count);
    let (sin, cos) = degrees.to_radians().sin_cos();
    scales.extend((0..scale_count).map(|i| {
        let distance_short = shape_scale * (i + 1) as f32;
        let distance_long = shape_scale * (i + 2) as f32;
        let verts = [
            (-distance_short, 0.),
            (-distance_short * cos, -distance_short * sin),
            (-distance_long * cos, -distance_long * sin),
            (-distance_long, 0.),
            (-distance_long * cos, distance_long * sin),
            (-distance_short * cos, distance_short * sin),
        ];
        let ports = verts.to_standard_ports(spacing, port_flags);
        Scale::new(verts, ports)
            // .remove_ports_on_sides([0, 2, 3, 5])
            // .add_ports([Port::none(0), Port::none(2), Port::none(3), Port::none(5)])
    }));
    scales
}

pub fn curve_tool_asym<T: Into<Don> + Clone>(
    v: impl AsRef<[(T, T)]>,
    segment_count: usize,
    port_flags: PortFlags,
    negative: bool,
    spacing: impl Into<Don>,
) -> Vec<Scale> {
    let spacing = spacing.into().f();
    let angle_step = -FRAC_PI_2 / segment_count as f32;
    v.as_ref()
        .iter()
        .map(|(x, y)| {
            let x = x.clone().into().f();
            let y = y.clone().into().f();
            let mut verts = Vec::with_capacity(2 + segment_count);
            verts.push(Default::default());
            verts.push(do2(0., y));
            verts.extend((0..segment_count - 1).map(|i| {
                if negative {
                    let (sin, cos) = (FRAC_PI_2 + angle_step * (segment_count - 1 - i) as f32).sin_cos();
                    do2(
                        x - x * cos,
                        y - y * sin,
                    )
                } else {
                    let (sin, cos) = (FRAC_PI_2 + angle_step * (1 + i) as f32).sin_cos();
                    do2(
                        x * cos,
                        y * sin,
                    )
                }
            }));
            verts.push(do2(x, 0.));
            let ports = verts.to_standard_ports(spacing, port_flags);
            Scale::new(verts, ports)
        })
        .collect()
}

pub fn curve_tool_asym_horizontally_even<T: Into<Don> + Clone>(
    v: impl AsRef<[(T, T)]>,
    segment_count: usize,
    port_flags: PortFlags,
    negative: bool,
    spacing: impl Into<Don>,
) -> Vec<Scale> {
    let spacing = spacing.into().f();
    // let angle_step = -FRAC_PI_2 / segment_count as f32;
    v.as_ref()
        .iter()
        .map(|(x, y)| {
            let x = x.clone().into().f();
            let y = y.clone().into().f();
            let mut verts = Vec::with_capacity(2 + segment_count);
            verts.push(Default::default());
            verts.push(do2(0., y));
            verts.extend((0..segment_count - 1).map(|i| {
                if negative {
                    // let (sin, cos) = (FRAC_PI_2 + angle_step * (segment_count - 1 - i) as f32).sin_cos();
                    let segment_x = x / (segment_count) as f32 * (1 + i) as f32;
                    // let segment_y = y * (1. + (segment_x - x) / x);
                    let segment_y = y * (1. - (1. - (segment_x - x) * (segment_x - x) / x / x).sqrt());
                    do2(
                        segment_x,
                        segment_y,
                    )
                } else {
                    // let angle = FRAC_PI_2 + angle_step * (1 + i) as f32;
                    let segment_x = x / (segment_count) as f32 * (1 + i) as f32;
                    // let segment_y = segment_x * angle.tan() * y / x;
                    // let segment_y = angle.sin() * y;
                    // let segment_y = (2. * (y / (segment_count) as f32 * (1 + i) as f32).powi(2) - (y / (segment_count) as f32 * (1 + i) as f32).powi(2)).sqrt();
                    // let segment_y = (y * y * (1. - segment_x * segment_x / x / x)).sqrt();
                    let segment_y = y * ((1. - segment_x * segment_x / x / x)).sqrt();
                    do2(
                        segment_x,
                        segment_y,
                    )
                }
            }));
            verts.push(do2(x, 0.));
            let ports = verts.to_standard_ports(spacing, port_flags);
            Scale::new(verts, ports)
        })
        .collect()
}

pub fn curve_tool_asym_horizontally_specified<T: Into<Don> + Clone>(
    v: impl AsRef<[(T, T, Vec<f32>)]>,
    port_flags: PortFlags,
    negative: bool,
    spacing: impl Into<Don>,
) -> Vec<Scale> {
    let spacing = spacing.into().f();
    // let angle_step = -FRAC_PI_2 / segment_count as f32;
    v.as_ref()
        .iter()
        .map(|(x, y, x_pos_fractions)| {
            let x = x.clone().into().f();
            let y = y.clone().into().f();
            let mut verts = Vec::with_capacity(2 + x_pos_fractions.len());
            verts.push(Default::default());
            verts.push(do2(0., y));
            verts.extend(x_pos_fractions.into_iter().map(|segment_x| {
                let segment_x = segment_x * x;
                if negative {
                    let segment_y = y * (1. - (1. - (segment_x - x) * (segment_x - x) / x / x).sqrt());
                    do2(
                        segment_x,
                        segment_y,
                    )
                } else {
                    let segment_y = y * ((1. - segment_x * segment_x / x / x)).sqrt();
                    do2(
                        segment_x,
                        segment_y,
                    )
                }
            }));
            verts.push(do2(x, 0.));
            let ports = verts.to_standard_ports(spacing, port_flags);
            Scale::new(verts, ports)
        })
        .collect()
}