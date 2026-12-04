use crate::prelude::*;

impl ModTool {
    pub fn scales_to_shape(&mut self, scales: Vec<Scale>) -> ToolShapeId {
        let shape = Shape::new(0, scales);
        self.shape(shape)
    }
    pub fn scales_to_mirrored_shape(&mut self, scales: Vec<Scale>) -> (ToolShapeId, ToolShapeId) {
        let shape = Shape::new(0, scales);
        let shape_id = self.current_shape_id;
        let tool_shape_id = self.shape(shape);
        let mirror_tool_shape_id = self.mirror_tool(shape_id);
        (tool_shape_id, mirror_tool_shape_id)
    }
    pub fn scales_to_shroud_shape(&mut self, mut scales: Vec<Scale>) -> ToolShapeId {
        scales.truncate(1);
        let shape = Shape::new(0, scales.remove_ports().add_port(SHROUD_PORT));
        self.shape(shape)
    }
    pub fn scale_to_shroud_shape(&mut self, scale: Scale) -> ToolShapeId {
        let shape = Shape::new(0, Vec::from([scale.remove_ports().add_port(SHROUD_PORT)]));
        self.shape(shape)
    }
    pub fn verts_to_shroud_shape(&mut self, verts: Vec<Do2>) -> ToolShapeId {
        let shape = Shape::new(0, Vec::from([Scale::from_verts(verts).add_port(SHROUD_PORT)]));
        self.shape(shape)
    }
}
