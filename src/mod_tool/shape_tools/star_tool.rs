use crate::prelude::*;

impl ModTool {
    pub fn star_tool(
        &mut self,
        point_count: usize,
        scale_count: usize,
        peak_dist: impl Into<Don>,
        trough_dist: impl Into<Don>,
        rotation_degrees: impl Into<Don>,
        port_flags: PortFlags,
    ) -> ToolShapeId {
        assert!(point_count >= 3);
        let shapes = self.r#mod.shapes.get_or_insert_default();
        let tool_shape_id = shapes.len();
        let spacing = self.port_spacing;
        let shape_id = id(&mut self.current_shape_id);
        shapes.push(Shape::new(
            shape_id,
            star_tool(
                point_count,
                scale_count,
                peak_dist,
                trough_dist,
                rotation_degrees,
                port_flags,
                spacing,
            ),
        ));
        ToolShapeId::Custom(tool_shape_id, shape_id)
    }
}

pub fn star_tool(
    point_count: usize,
    scale_count: usize,
    peak_dist: impl Into<Don>,
    trough_dist: impl Into<Don>,
    rotation_degrees: impl Into<Don>,
    port_flags: PortFlags,
    spacing: impl Into<Don>,
) -> Vec<Scale> {
    let spacing = spacing.into().f();
    let peak_dist = peak_dist.into().f();
    let trough_dist = trough_dist.into().f();
    let rotation_radians = rotation_degrees.into().f().to_radians();
    let angle_step = TAU / point_count as f32;
    let trough_sin_cos = (0..point_count)
        .map(|i| {
            let radians = rotation_radians + angle_step * (0.5 + i as f32);
            radians.sin_cos()
        })
        .collect::<Vec<_>>();
    let peak_sin_cos = (0..point_count)
        .map(|i| {
            let radians = rotation_radians + angle_step * (i + 1) as f32;
            radians.sin_cos()
        })
        .collect::<Vec<_>>();
    (0..scale_count)
        .map(|scale_idx| {
            let mut verts = Vec::new();
            let trough = trough_dist * (scale_idx + 1) as f32;
            let peak = peak_dist * (scale_idx + 1) as f32;
            (0..point_count).for_each(|i| {
                let (sin, cos) = trough_sin_cos[i];
                verts.push((don(trough) * cos, don(trough) * sin));
                let (sin, cos) = peak_sin_cos[i];
                verts.push((don(peak) * cos, don(peak) * sin));
            });
            let ports = (0..point_count)
                .flat_map(|i| {
                    standard_ports(
                        i as i32,
                        verts[0].clone(),
                        verts[1].clone(),
                        spacing,
                        port_flags,
                    )
                })
                .collect::<Vec<_>>();
            Scale::new(verts, ports)
        })
        .collect()
}
