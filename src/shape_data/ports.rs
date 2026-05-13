// use crate::prelude::*;

// #[derive(Default, Clone, Deref, DerefMut)]
// pub struct Ports(Vec<Port>);
// pub trait PortsTrait {
//     fn to_ports(self) -> impl IntoIterator<Item = Port>;
// }
// impl PortsTrait for Vec<Port> {
//     fn to_ports(self) -> impl IntoIterator<Item = Port> {
//         self.into_iter()
//     }
// }
// impl PortsTrait for Ports {
//     fn to_ports(self) -> impl IntoIterator<Item = Port> {
//         self.iter().cloned()
//     }
// }
