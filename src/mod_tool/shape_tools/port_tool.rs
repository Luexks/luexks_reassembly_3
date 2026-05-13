use crate::prelude::*;

pub fn standard_ports(
    side: i32,
    a: impl Into<Do2>,
    b: impl Into<Do2>,
    spacing: impl Into<Don>,
    port_flags: PortFlags,
) -> Vec<Port> {
    let spacing = spacing.into().f();
    let length = dist(a, b);
    let port_count = (length / spacing) as usize;
    if port_count == 0 {
        return Vec::from([Port::middle(side, port_flags)]);
    }
    (0..port_count)
        .map(|i| {
            Port(
                side,
                don(length / 2. + spacing * (0.5 + i as f32 - port_count as f32 / 2.))
                    / don(length),
                port_flags,
            )
        })
        .collect()
}

#[allow(clippy::too_many_arguments)]
pub fn leaning_ports(
    side: i32,
    a: impl Into<Do2>,
    b: impl Into<Do2>,
    spacing: impl Into<Don>,
    port_flags: PortFlags,
    from_a_to_b: bool,
    edge_port: bool,
    initial_spacing: impl Into<f32>,
) -> Vec<Port> {
    let initial_spacing = initial_spacing.into();
    let spacing = spacing.into().f();
    let length = dist(a, b);
    let port_count = (length / spacing) as usize;
    if port_count == 0 {
        return Vec::from([Port::middle(side, port_flags)]);
    }
    let mut ports = (0..port_count)
        .map(|i| {
            Port(
                side,
                don(if from_a_to_b {
                    initial_spacing + spacing * i as f32
                } else {
                    length - initial_spacing - spacing * i as f32
                }) / don(length),
                port_flags,
            )
        })
        .collect();
    if !edge_port {
        return ports;
    }
    let remainder = length % spacing;
    if remainder == 0. {
        return ports;
    }
    ports.push(Port(
        side,
        don(if from_a_to_b {
            1. - remainder / 2.
        } else {
            0. + remainder / 2.
        }) / don(length),
        port_flags,
    ));
    ports
}

pub trait ToPorts {
    fn to_standard_ports(&self, spacing: impl Into<Don>, port_flags: PortFlags) -> Vec<Port>;
}
impl ToPorts for Vec<Do2> {
    fn to_standard_ports(&self, spacing: impl Into<Don>, port_flags: PortFlags) -> Vec<Port> {
        let spacing = spacing.into().f();
        self.iter()
            .cycle()
            .take(self.len() + 1)
            .enumerate()
            .map_windows(|[(side, a), (_, b)]| {
                standard_ports(
                    *side as i32,
                    (**a).clone(),
                    (**b).clone(),
                    spacing,
                    port_flags,
                )
            })
            .flatten()
            .collect()
    }
}
impl ToPorts for Vec<(f32, f32)> {
    fn to_standard_ports(&self, spacing: impl Into<Don>, port_flags: PortFlags) -> Vec<Port> {
        let spacing = spacing.into().f();
        self.iter()
            .cycle()
            .take(self.len() + 1)
            .enumerate()
            .map_windows(|[(side, a), (_, b)]| {
                standard_ports(*side as i32, **a, **b, spacing, port_flags)
            })
            .flatten()
            .collect()
    }
}
impl ToPorts for [(f32, f32)] {
    fn to_standard_ports(&self, spacing: impl Into<Don>, port_flags: PortFlags) -> Vec<Port> {
        let spacing = spacing.into().f();
        self.iter()
            .cycle()
            .take(self.len() + 1)
            .enumerate()
            .map_windows(|[(side, a), (_, b)]| {
                standard_ports(*side as i32, **a, **b, spacing, port_flags)
            })
            .flatten()
            .collect()
    }
}
impl ToPorts for Vec<(Don, Don)> {
    fn to_standard_ports(&self, spacing: impl Into<Don>, port_flags: PortFlags) -> Vec<Port> {
        let spacing = spacing.into().f();
        self.iter()
            .cloned()
            .cycle()
            .take(self.len() + 1)
            .enumerate()
            .map_windows(|[(side, a), (_, b)]| {
                standard_ports(*side as i32, a.clone(), b.clone(), spacing, port_flags)
            })
            .flatten()
            .collect()
    }
}
