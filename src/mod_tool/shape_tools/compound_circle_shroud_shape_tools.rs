use crate::prelude::*;

impl ModTool {
    pub fn pill_shroud_shape_tool(&mut self, size: impl Into<Do2>) -> ToolShapeId {
        let (width, height) = size.into().f();
        let (half_width, half_height) = (width / 2., height / 2.);
        let mut verts = Vec::new();
        let angle_step = TAU / 32.;
        (0..16).for_each(|i| {
            let angle = PI / 2. + angle_step * i as f32;
            let (sin, cos) = angle.sin_cos();
            verts.push(do2(
                half_height * cos - half_width + half_height,
                half_height * sin,
            ));
        });
        (0..16).for_each(|i| {
            let angle = PI * 3. / 2. + angle_step * i as f32;
            let (sin, cos) = angle.sin_cos();
            verts.push(do2(
                half_height * cos + half_width - half_height,
                half_height * sin,
            ));
        });
        self.scale_to_shroud_shape(Scale::from_verts(verts))
    }
}
