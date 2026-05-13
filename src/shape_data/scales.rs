use crate::prelude::*;

pub trait Scales {
    fn set_side_port_flags(self, side: i32, port_flags: PortFlags) -> Self;
    fn and(self, scales: Vec<Scale>) -> Self;
    fn remove_ports(self) -> Self;
    fn remove_ports_on_side(self, side: i32) -> Self;
    fn remove_ports_on_sides(self, sides: impl AsRef<[i32]>) -> Self;
    fn add_port(self, port: Port) -> Self;
    fn add_ports(self, ports: impl AsRef<[Port]>) -> Self;
}
impl Scales for Vec<Scale> {
    fn set_side_port_flags(self, side: i32, port_flags: PortFlags) -> Self {
        self.into_iter()
            .map(|scale| scale.set_side_port_flags(side, port_flags))
            .collect()
    }
    fn and(mut self, scales: Vec<Scale>) -> Self {
        self.extend(scales);
        self
    }
    fn remove_ports(self) -> Self {
        self.into_iter().map(|scale| scale.remove_ports()).collect()
    }
    fn remove_ports_on_side(self, side: i32) -> Self {
        self.into_iter()
            .map(|scale| scale.remove_ports_on_side(side))
            .collect()
    }
    fn remove_ports_on_sides(self, sides: impl AsRef<[i32]>) -> Self {
        let sides = sides.as_ref();
        self.into_iter()
            .map(|scale| scale.remove_ports_on_sides(sides))
            .collect()
    }
    fn add_port(self, port: Port) -> Self {
        self.into_iter()
            .map(|scale| scale.add_port(port.clone()))
            .collect()
    }
    fn add_ports(self, ports: impl AsRef<[Port]>) -> Self {
        let ports = ports.as_ref();
        self.into_iter()
            .map(|scale| scale.add_ports(ports))
            .collect()
    }
}
