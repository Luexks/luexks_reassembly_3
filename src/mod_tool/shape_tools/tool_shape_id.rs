use crate::prelude::*;

impl ModTool {
    pub fn get_shape(&mut self, tool_shape_id: impl AsRef<ToolShapeId>) -> &Shape {
        let shapes = self.shapes();
        tool_shape_id.as_ref().to_shape(shapes)
    }
    pub fn shape_id(&mut self, tool_shape_id: impl AsRef<ToolShapeId>) -> String {
        let shapes = self.shapes();
        tool_shape_id.as_ref().to_shape(shapes).id.clone()
    }
    pub fn get_scales(&mut self, tool_shape_id: impl AsRef<ToolShapeId>) -> Vec<Scale> {
        self.get_shape(tool_shape_id).scales.clone()
    }
}
#[derive(Clone)]
pub enum ToolShapeId {
    Vanilla(String),
    Custom(usize, i32),
}
use std::fmt::*;
impl Display for ToolShapeId {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        let s = match self {
            Self::Vanilla(s) => s,
            Self::Custom(_, s) => &(*s).to_string(),
        };
        write!(f, "{}", s)
    }
}
impl From<ToolShapeId> for String {
    fn from(value: ToolShapeId) -> Self {
        value.to_string()
    }
}
impl From<&ToolShapeId> for String {
    fn from(value: &ToolShapeId) -> Self {
        value.to_string()
    }
}
impl AsRef<ToolShapeId> for ToolShapeId {
    fn as_ref(&self) -> &ToolShapeId {
        self
    }
}
pub trait ToolShapeIdTrait {
    fn to_shape<'a>(&self, shapes: &'a Shapes) -> &'a Shape;
    fn to_name(&self, shapes: &Shapes) -> String;
    fn scale_count(&self, shapes: &Shapes) -> usize;
}
impl ToolShapeIdTrait for &str {
    fn to_shape<'a>(&self, _shapes: &'a Shapes) -> &'a Shape {
        todo!()
    }
    fn to_name(&self, _shapes: &Shapes) -> String {
        self.to_string()
    }
    fn scale_count(&self, _shapes: &Shapes) -> usize {
        todo!()
    }
}
impl ToolShapeIdTrait for String {
    fn to_shape<'a>(&self, shapes: &'a Shapes) -> &'a Shape {
        self.as_str().to_shape(shapes)
    }
    fn to_name(&self, shapes: &Shapes) -> String {
        self.as_str().to_name(shapes)
    }
    fn scale_count(&self, shapes: &Shapes) -> usize {
        self.as_str().scale_count(shapes)
    }
}
impl ToolShapeIdTrait for usize {
    fn to_shape<'a>(&self, shapes: &'a Shapes) -> &'a Shape {
        shapes.get(*self).expect("Shape not defined")
    }
    fn to_name(&self, shapes: &Shapes) -> String {
        self.to_shape(shapes).id.clone()
    }
    fn scale_count(&self, shapes: &Shapes) -> usize {
        let shape = self.to_shape(shapes);
        if let Some(mirror_of) = shape.mirror_of {
            let mirror_of = mirror_of.to_string();
            return shapes
                .iter()
                .find(|other_shape| mirror_of == other_shape.id)
                .expect("Mirror not defined")
                .scales
                .len();
        }
        self.to_shape(shapes).scales.len()
    }
}
impl ToolShapeIdTrait for ToolShapeId {
    fn to_shape<'a>(&self, shapes: &'a Shapes) -> &'a Shape {
        match self {
            Self::Vanilla(x) => x.to_shape(shapes),
            Self::Custom(x, _) => x.to_shape(shapes),
        }
    }
    fn to_name(&self, shapes: &Shapes) -> String {
        match self {
            Self::Vanilla(x) => x.to_name(shapes),
            Self::Custom(x, _) => x.to_name(shapes),
        }
    }
    fn scale_count(&self, shapes: &Shapes) -> usize {
        match self {
            Self::Vanilla(x) => x.scale_count(shapes),
            Self::Custom(x, _) => x.scale_count(shapes),
        }
    }
}
