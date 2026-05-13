use crate::prelude::*;

impl ModTool {
    pub fn right_tri_tool<T, V>(&'_ mut self, v: V) -> (ToolShapeId, ToolShapeId)
    where
        T: Into<Don> + Clone,
        V: AsRef<[(T, T)]>,
    {
        let v = v.as_ref();
        let shapes = self.r#mod.shapes.get_or_insert_default();
        let tool_shape_id = shapes.len();
        let spacing = self.port_spacing;
        let current_shape_id: &mut i32 = &mut self.current_shape_id;
        let shape_id = id(current_shape_id);
        shapes.push(Shape::new(shape_id, right_tri_tool(v, spacing)));
        let mirror_shape_id = id(current_shape_id);
        let mirror_tool_shape_id = shapes.len();
        shapes.push(Shape::mirror(mirror_shape_id, shape_id));
        (
            ToolShapeId::Custom(tool_shape_id, shape_id),
            ToolShapeId::Custom(mirror_tool_shape_id, mirror_shape_id),
        )
    }
}

pub fn right_tri_tool(
    v: &[(impl Into<Don> + Clone, impl Into<Don> + Clone)],
    spacing: impl Into<Don>,
) -> Vec<Scale> {
    let spacing = spacing.into().f();
    v.iter()
        .cloned()
        .map(|(x, y)| {
            let x = x.into().f() / 2.;
            let y = y.into().f() / 2.;
            let a = (-x, -y);
            let b = (-x, y);
            let c = (x, -y);
            Scale::new(
                Vec::from([a, b, c]),
                [
                    leaning_ports(
                        0,
                        a,
                        b,
                        spacing,
                        PortFlags::default(),
                        true,
                        true,
                        spacing / 2.,
                    ),
                    standard_ports(1, b, c, spacing, PortFlags::default()),
                    leaning_ports(
                        2,
                        c,
                        a,
                        spacing,
                        PortFlags::default(),
                        false,
                        true,
                        spacing / 2.,
                    ),
                ]
                .into_iter()
                .flatten(),
            )
        })
        .collect()
}
