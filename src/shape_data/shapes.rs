use crate::prelude::*;

#[derive(Default, Clone, Deref, DerefMut)]
pub struct Shapes(Vec<Shape>);
use std::fmt::*;
impl Display for Shapes {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        let mut s = String::new();
        self.0.iter().for_each(|shape| {
            s.push('\n');
            s.push_str(&shape.to_string());
        });
        if !s.is_empty() {
            s.push('\n');
        }
        write!(f, "{}", brace(s))
    }
}
