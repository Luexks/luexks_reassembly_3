use crate::prelude::*;
raw_tools_macro!(Shape);

impl ModTool {
    pub fn shape_from_raw_str(&mut self, s: &str) -> ToolShapeId {
        let shapes = self.r#mod.shapes.get_or_insert_default();
        let tool_shape_id = shapes.len();
        let shape_id = id(&mut self.current_shape_id);
        shapes.push(Shape::new(shape_id, Vec::new()).raw_str(s));
        ToolShapeId::Custom(tool_shape_id, shape_id)
    }
    pub fn shape_from_raw_file(&mut self, path: &str) -> ToolShapeId {
        self.shape_from_raw_str(&raw_tools_import!(path))
    }
    pub fn shape_from_raw_scale_str(&mut self, s: &str) -> ToolShapeId {
        let shapes = self.r#mod.shapes.get_or_insert_default();
        let tool_shape_id = shapes.len();
        let shape_id = id(&mut self.current_shape_id);
        shapes.push(Shape::new(
            shape_id,
            Vec::from([Scale::new(Vec::<(f32, f32)>::new(), Vec::new()).raw_str(s)]),
        ));
        ToolShapeId::Custom(tool_shape_id, shape_id)
    }
    pub fn shape_from_raw_scale_file(&mut self, path: &str) -> ToolShapeId {
        self.shape_from_raw_scale_str(&raw_tools_import!(path))
    }
    pub fn shroud_shape_from_raw_verts_str(&mut self, s: &str) -> ToolShapeId {
        let shapes = self.r#mod.shapes.get_or_insert_default();
        let tool_shape_id = shapes.len();
        let shape_id = id(&mut self.current_shape_id);
        let s = &format!("verts={{ {} }} ports={{ {{0,0}} }}", s);
        shapes.push(Shape::new(
            shape_id,
            Vec::from([Scale::new(Vec::<(f32, f32)>::new(), Vec::new()).raw_str(s)]),
        ));
        ToolShapeId::Custom(tool_shape_id, shape_id)
    }
    pub fn shroud_shape_from_raw_verts_file(&mut self, path: &str) -> ToolShapeId {
        self.shroud_shape_from_raw_verts_str(&raw_tools_import!(path))
    }
}
