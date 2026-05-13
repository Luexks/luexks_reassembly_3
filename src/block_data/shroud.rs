use crate::prelude::*;

struct_macro!(ShroudLayer {
    shape: String,
    size: Do2,
    offset: Do3,
    taper: Don,
    angle: Don,
    tri_color_id: i32,
    tri_color1_id: i32,
    line_color_id: i32,
    count: i32,
});

#[derive(Default, Clone)]
pub struct Shroud(Vec<ShroudLayer>);
impl Display for Shroud {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        let mut s = String::new();
        self.0.iter().for_each(|shroud_layer| {
            s.push('\n');
            s.push_str(&shroud_layer.to_string());
        });
        if !s.is_empty() {
            s.push('\n');
        }
        write!(f, "{}", brace(s))
    }
}
impl Shroud {
    pub fn new<const N: usize>(shroud_layers: [ShroudLayer; N]) -> Self {
        Self(Vec::from(shroud_layers))
    }
}
