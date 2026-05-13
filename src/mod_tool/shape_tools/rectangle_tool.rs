use crate::prelude::*;

impl ModTool {
    pub fn rectangle_tool<T, V>(&'_ mut self, v: V) -> ToolShapeId
    where
        T: Into<Don> + Clone,
        V: AsRef<[(T, T)]>,
    {
        let v = v.as_ref();
        let shapes = self.r#mod.shapes.get_or_insert_default();
        let tool_shape_id = shapes.len();
        let spacing = self.port_spacing;
        let shape_id = id(&mut self.current_shape_id);
        shapes.push(Shape::new(shape_id, rectangle_tool(v, spacing)));
        ToolShapeId::Custom(tool_shape_id, shape_id)
    }
}

pub fn rectangle_tool<T: Into<Don> + Clone>(
    v: impl AsRef<[(T, T)]>,
    spacing: impl Into<Don>,
) -> Vec<Scale> {
    let spacing = spacing.into().f();
    v.as_ref()
        .iter()
        .map(|(x, y)| {
            let x = x.clone().into().f() / 2.;
            let y = y.clone().into().f() / 2.;
            let a = (-x, -y);
            let b = (-x, y);
            let c = (x, y);
            let d = (x, -y);
            Scale::new(
                Vec::from([a, b, c, d]),
                [
                    standard_ports(0, a, b, spacing, PortFlags::default()),
                    standard_ports(1, b, c, spacing, PortFlags::default()),
                    standard_ports(2, a, b, spacing, PortFlags::default()),
                    standard_ports(3, b, c, spacing, PortFlags::default()),
                ]
                .into_iter()
                .flatten(),
            )
        })
        .collect()
}
