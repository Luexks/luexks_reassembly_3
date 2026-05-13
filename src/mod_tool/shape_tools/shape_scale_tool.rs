use crate::prelude::*;

impl ModTool {
    pub fn shape_scale(&mut self, shape_scale: impl Into<Don>) -> f32 {
        self.shape_scale = shape_scale.into().f();
        self.shape_scale
    }
}
