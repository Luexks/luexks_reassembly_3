use crate::prelude::*;

impl ModTool {
    pub fn mirror_tool(&mut self, mirror_of: i32) -> ToolShapeId {
        let shapes = self.r#mod.shapes.get_or_insert_default();
        let tool_shape_id = shapes.len();
        let shape_id = id(&mut self.current_shape_id);
        shapes.push(Shape::mirror(shape_id, mirror_of));
        ToolShapeId::Custom(tool_shape_id, shape_id)
    }
}
