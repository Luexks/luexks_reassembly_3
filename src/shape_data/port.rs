use crate::prelude::*;

#[derive(Default, Clone)]
pub struct Port(pub i32, pub Don, pub PortFlags);
flags!(PortFlags {
    NONE,
    NORMAL,
    THRUSTER_OUT,
    THRUSTER_IN,
    WEAPON_OUT,
    WEAPON_IN,
    LAUNCHER,
    MISSILE,
    ROOT,
});
use std::fmt::*;
impl Display for Port {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        let mut s = self.0.to_string();
        s.push(',');
        s.push_str(&self.1.to_string());
        if *self.2 != 0 {
            s.push(',');
            s.push_str(&self.2.to_string());
        }
        write!(f, "{}", brace(s))
    }
}
impl Port {
    pub fn new(side: i32, pos: impl Into<Don>, port_flags: PortFlags) -> Self {
        Self(side, pos.into(), port_flags)
    }
    pub fn middle(side: i32, port_flags: PortFlags) -> Self {
        Self(side, don(1) / don(2), port_flags)
    }
    pub fn none(side: i32) -> Self {
        Self(side, don(0), PortFlags::NONE)
    }
    pub fn normal(side: i32, pos: impl Into<Don>) -> Self {
        Self(side, pos.into(), PortFlags::none())
    }
}
pub const SHROUD_PORT: Port = Port(0, Don(Num::Num(0.), Vec::new()), PortFlags::none());
