use crate::prelude::*;

impl ModTool {
    pub fn shape(&mut self, mut shape: Shape) -> ToolShapeId {
        let shapes = self.r#mod.shapes.get_or_insert_default();
        let tool_shape_id = shapes.len();
        let current_shape_id = &mut self.current_shape_id;
        let shape_id = id(current_shape_id);
        shape.id = shape_id.to_string();
        shapes.push(shape);
        ToolShapeId::Custom(tool_shape_id, shape_id)
    }
}
