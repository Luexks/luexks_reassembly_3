use crate::prelude::*;

#[derive(Clone)]
pub struct GridPlus<T: Into<Don> + Clone> {
    inner_width: T,
    inner_height: T,
    left_length: T,
    right_length: T,
    up_down_length: T,
}
impl<T: Into<Don> + Clone> GridPlus<T> {
    pub fn new(
        inner_width: T,
        inner_height: T,
        left_length: T,
        right_length: T,
        up_down_length: T,
    ) -> Self {
        Self {
            inner_width,
            inner_height,
            left_length,
            right_length,
            up_down_length,
        }
    }
}
impl<T: Into<Don> + Clone> From<GridPlus<T>> for (Don, Don, Don, Don, Don) {
    fn from(value: GridPlus<T>) -> Self {
        (
            value.inner_width.into(),
            value.inner_height.into(),
            value.left_length.into(),
            value.right_length.into(),
            value.up_down_length.into(),
        )
    }
}
impl ModTool {
    pub fn grid_plus_tool<T: Into<Don> + Clone>(
        &'_ mut self,
        v: impl AsRef<[GridPlus<T>]>,
        port_flags: PortFlags,
    ) -> ToolShapeId {
        let shapes = self.r#mod.shapes.get_or_insert_default();
        let tool_shape_id = shapes.len();
        let spacing = self.port_spacing;
        let shape_id = id(&mut self.current_shape_id);
        shapes.push(Shape::new(shape_id, grid_plus_tool(v, spacing, port_flags)));
        ToolShapeId::Custom(tool_shape_id, shape_id)
    }
}
pub fn grid_plus_tool<T: Into<Don> + Clone>(
    grid_plus: impl AsRef<[GridPlus<T>]>,
    spacing: impl Into<Don>,
    port_flags: PortFlags,
) -> Vec<Scale> {
    let spacing = spacing.into().f();
    grid_plus
        .as_ref()
        .iter()
        .cloned()
        .map(|grid_plus| {
            let (inner_width, inner_height, left_length, right_length, up_down_length) =
                &grid_plus.into();
            let a = (-inner_width / 2, -inner_height / 2);
            let b = (-inner_width / 2 - left_length, -inner_height / 2);
            let c = (-inner_width / 2 - left_length, inner_height / 2);
            let d = (-inner_width / 2, inner_height / 2);
            let e = (-inner_width / 2, inner_height / 2 + up_down_length);
            let f = (inner_width / 2, inner_height / 2 + up_down_length);
            let g = (inner_width / 2, inner_height / 2);
            let h = (inner_width / 2 + right_length, inner_height / 2);
            let i = (inner_width / 2 + right_length, -inner_height / 2);
            let j = (inner_width / 2, -inner_height / 2);
            let k = (inner_width / 2, -inner_height / 2 - up_down_length);
            let l = (-inner_width / 2, -inner_height / 2 - up_down_length);
            let verts = [a, b, c, d, e, f, g, h, i, j, k, l];
            let ports = verts.to_vec().to_standard_ports(spacing, port_flags);
            Scale::new(verts, ports)
        })
        .collect()
}
