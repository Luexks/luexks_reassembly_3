use crate::prelude::*;

impl ModTool {
    pub fn port_spacing(&mut self, shape_spacing: impl Into<Don>) -> f32 {
        self.port_spacing = shape_spacing.into().f();
        self.port_spacing
    }
}
