use crate::prelude::*;

#[derive(Default, Clone)]
pub struct Scale {
    pub verts: Vec<Do2>,
    pub ports: Vec<Port>,
    pub raw: Option<String>,
}
impl Scale {
    // pub fn new<T: Into<Do2>, const N: usize>(verts: [T; N], ports: Vec<Port>) -> Self {
    // pub fn new(verts: Vec<impl Into<Do2>>, ports: Vec<Port>) -> Self {
    pub fn new(
        verts: impl IntoIterator<Item = impl Into<Do2>>,
        // ports: impl Into<Ports>,
        ports: impl IntoIterator<Item = Port>,
    ) -> Self {
        Self {
            verts: verts
                .into_iter()
                .map(|vert| vert.into())
                .collect::<Vec<_>>(),
            // ports: ports.to_ports().into_iter().collect(),
            ports: ports.into_iter().collect(),
            ..Default::default()
        }
    }
    pub fn from_verts(verts: impl IntoIterator<Item = impl Into<Do2>>) -> Self {
        Self {
            verts: verts
                .into_iter()
                .map(|vert| vert.into())
                .collect::<Vec<_>>(),
            ..Default::default()
        }
    }
    pub fn raw(mut self, raw: String) -> Self {
        self.raw = Some(raw);
        self
    }
    pub fn set_side_port_flags(mut self, side: i32, port_flags: PortFlags) -> Self {
        self.ports.iter_mut().for_each(|port| {
            if port.0 == side {
                port.2 = port_flags;
            }
        });
        self
    }
    pub fn remove_ports(mut self) -> Self {
        self.ports.clear();
        self
    }
    pub fn remove_ports_on_side(mut self, side: i32) -> Self {
        self.ports.retain(|port| port.0 != side);
        self
    }
    pub fn remove_ports_on_sides(mut self, sides: impl AsRef<[i32]>) -> Self {
        let sides = sides.as_ref();
        self.ports.retain(|port| !sides.contains(&port.0));
        self
    }
    pub fn add_port(mut self, port: Port) -> Self {
        self.ports.push(port);
        self
    }
    pub fn add_ports(mut self, ports: impl AsRef<[Port]>) -> Self {
        let ports = ports.as_ref();
        self.ports.extend_from_slice(ports);
        self
    }
    pub fn none_side(mut self, side: i32) -> Self {
        self = self.remove_ports_on_side(side);
        self.add_port(Port::none(side))
    }
    pub fn none_sides(self, sides: impl AsRef<[i32]>) -> Self {
        let sides = sides.as_ref();
        self.remove_ports_on_sides(sides).add_ports(
            sides
                .as_ref()
                .iter()
                .map(|side| Port::none(*side))
                .collect::<Vec<_>>(),
        )
    }
}
use std::fmt::*;
impl Display for Scale {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        let mut s = String::new();
        if !self.verts.is_empty() {
            s.push_str(&tab(2));
            s.push_str("verts={");
            self.verts.iter().for_each(|vert| {
                s.push(' ');
                s.push_str(&vert.to_string());
            });
            s.push(' ');
            s.push('}');
            s.push(' ');
        }
        if !self.ports.is_empty() {
            s.push_str("ports={");
            self.ports.iter().for_each(|port| {
                s.push(' ');
                s.push_str(&port.to_string());
            });
            s.push(' ');
            s.push('}');
        }
        if let Some(raw) = &self.raw {
            s.push(' ');
            s.push_str(raw);
        }
        write!(f, "{}", nlbrace(s, 1))
    }
}
