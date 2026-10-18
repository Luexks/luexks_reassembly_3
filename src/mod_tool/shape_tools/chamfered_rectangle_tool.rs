use crate::prelude::*;

#[derive(Default, Clone)]
pub struct ChamferedRectangle<T: Into<Don> + Clone> {
    pub width: T,
    pub height: T,
    pub top_right_chamfer: Chamfer<T>,
    pub top_left_chamfer: Chamfer<T>,
    pub bottom_right_chamfer: Chamfer<T>,
    pub bottom_left_chamfer: Chamfer<T>,
}
#[derive(Default, Clone)]
pub enum Chamfer<T: Into<Don> + Clone> {
    #[default]
    None,
    NoPorts(T),
    WithPorts(T),
}
impl<T: Into<Don> + Clone> From<ChamferedRectangle<T>>
    for (Don, Don, Chamfer<T>, Chamfer<T>, Chamfer<T>, Chamfer<T>)
{
    fn from(value: ChamferedRectangle<T>) -> Self {
        (
            value.width.into(),
            value.height.into(),
            value.top_right_chamfer,
            value.top_left_chamfer,
            value.bottom_right_chamfer,
            value.bottom_left_chamfer,
        )
    }
}

impl ModTool {
    pub fn chamfered_rectangle_tool<T, V>(&'_ mut self, v: V, port_flags: PortFlags) -> ToolShapeId
    where
        T: Into<Don> + Clone,
        V: AsRef<[ChamferedRectangle<T>]>,
    {
        let v = v.as_ref();
        let shapes = self.r#mod.shapes.get_or_insert_default();
        let tool_shape_id = shapes.len();
        let spacing = self.port_spacing;
        let shape_id = id(&mut self.current_shape_id);
        shapes.push(Shape::new(
            shape_id,
            chamfered_rectangle_tool(v, spacing, port_flags),
        ));
        ToolShapeId::Custom(tool_shape_id, shape_id)
    }
}

pub fn chamfered_rectangle_tool<T: Into<Don> + Clone>(
    v: impl AsRef<[ChamferedRectangle<T>]>,
    spacing: impl Into<Don>,
    port_flags: PortFlags,
) -> Vec<Scale> {
    let spacing = spacing.into().f();
    v.as_ref()
        .iter()
        .cloned()
        .map(|chamfered_rectangle| {
            chamfered_rectangle_scale(spacing, chamfered_rectangle, port_flags)
        })
        .collect()
}

fn chamfered_rectangle_scale<T: Into<Don> + Clone>(
    spacing: f32,
    chamfered_rectangle: ChamferedRectangle<T>,
    port_flags: PortFlags,
) -> Scale {
    use Chamfer::*;
    let (
        width,
        height,
        top_right_chamfer,
        top_left_chamfer,
        bottom_right_chamfer,
        bottom_left_chamfer,
    ) = chamfered_rectangle.into();
    let half_width = width / 2.;
    let half_height = height / 2.;
    let mut verts = Vec::new();
    let mut ports = Vec::new();
    let mut side = 0;
    match bottom_left_chamfer {
        None => verts.push(Do2(-half_width.clone(), -half_height.clone())),
        NoPorts(dist) => {
            let dist = dist.into();
            verts.push(Do2(
                -half_width.clone() + dist.clone(),
                -half_height.clone(),
            ));
            verts.push(Do2(-half_width.clone(), -half_height.clone() + dist));
            side += 1;
        }
        WithPorts(dist) => {
            let dist = dist.into();
            let a = Do2(-half_width.clone() + dist.clone(), -half_height.clone());
            let b = Do2(-half_width.clone(), -half_height.clone() + dist);
            ports.extend(standard_ports(
                side,
                a.clone(),
                b.clone(),
                spacing,
                port_flags,
            ));
            verts.push(a);
            verts.push(b);
            side += 1;
        }
    };
    side += 1;

    match top_left_chamfer {
        None => verts.push(Do2(-half_width.clone(), half_height.clone())),
        NoPorts(dist) => {
            let dist = dist.into();
            verts.push(Do2(-half_width.clone(), half_height.clone() - dist.clone()));
            verts.push(Do2(-half_width.clone() + dist, half_height.clone()));
            side += 1;
        }
        WithPorts(dist) => {
            let dist = dist.into();
            let a = Do2(-half_width.clone(), half_height.clone() - dist.clone());
            let b = Do2(-half_width.clone() + dist, -half_height.clone());
            ports.extend(standard_ports(
                side,
                a.clone(),
                b.clone(),
                spacing,
                port_flags,
            ));
            verts.push(a);
            verts.push(b);
            side += 1;
        }
    };
    side += 1;

    match top_right_chamfer {
        None => verts.push(Do2(half_width.clone(), half_height.clone())),
        NoPorts(dist) => {
            let dist = dist.into();
            verts.push(Do2(half_width.clone() - dist.clone(), half_height.clone()));
            verts.push(Do2(half_width.clone(), half_height.clone() - dist));
            side += 1;
        }
        WithPorts(dist) => {
            let dist = dist.into();
            let a = Do2(half_width.clone() - dist.clone(), half_height.clone());
            let b = Do2(half_width.clone(), half_height.clone() - dist);
            ports.extend(standard_ports(
                side,
                a.clone(),
                b.clone(),
                spacing,
                port_flags,
            ));
            verts.push(a);
            verts.push(b);
            side += 1;
        }
    };
    side += 1;

    match bottom_right_chamfer {
        None => verts.push(Do2(half_width.clone(), -half_height.clone())),
        NoPorts(dist) => {
            let dist = dist.into();
            verts.push(Do2(half_width.clone(), -half_height.clone() + dist.clone()));
            verts.push(Do2(half_width.clone() - dist, -half_height.clone()));
        }
        WithPorts(dist) => {
            let dist = dist.into();
            let a = Do2(half_width.clone(), -half_height.clone() + dist.clone());
            let b = Do2(half_width.clone() - dist, -half_height.clone());
            ports.extend(standard_ports(
                side,
                a.clone(),
                b.clone(),
                spacing,
                port_flags,
            ));
            verts.push(a);
            verts.push(b);
        }
    };

    Scale::new(verts, ports)
}
