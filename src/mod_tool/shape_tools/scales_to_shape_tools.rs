use crate::prelude::*;

impl ModTool {
    pub fn scales_to_shape(&mut self, scales: Vec<Scale>) -> ToolShapeId {
        let shape = Shape::new(0, scales);
        self.shape(shape)
    }
    pub fn scales_to_shroud_shape(&mut self, mut scales: Vec<Scale>) -> ToolShapeId {
        scales.truncate(1);
        let shape = Shape::new(0, scales.remove_ports().add_port(SHROUD_PORT));
        self.shape(shape)
    }
}
