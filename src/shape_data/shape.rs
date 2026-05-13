use crate::prelude::*;

#[derive(Default, Clone)]
pub struct Shape {
    pub id: String,
    pub scales: Vec<Scale>,
    pub radial_launcher: Option<bool>,
    pub mirror_of: Option<i32>,
    pub raw: Option<String>,
}
use std::fmt::*;
impl Display for Shape {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        let mut s = String::new();
        s.push(' ');
        s.push_str(&self.id.to_string());
        s.push(' ');
        if let Some(raw) = &self.raw {
            s.push_str(raw);
        } else {
            s.push('{');
            self.scales.iter().for_each(|scale| {
                s.push('\n');
                s.push_str(&scale.to_string());
            });
            if !self.scales.is_empty() {
                s.push('\n');
            }
            s.push('}');
        }
        display_option!(self, s, radial_launcher);
        display_option!(self, s, mirror_of);
        s.push(' ');
        write!(f, "{{{}}}", s)
    }
}
impl Shape {
    pub fn new(id: impl Display, scales: Vec<Scale>) -> Self {
        Self {
            id: id.to_string(),
            scales,
            ..Default::default()
        }
    }
    pub fn mirror(id: impl Display, mirror_of: i32) -> Self {
        Self {
            id: id.to_string(),
            mirror_of: Some(mirror_of),
            ..Default::default()
        }
    }
}
macro_rules! vanilla_shapes {
    ( $( $id:ident ),* $(,)? ) => {
        impl Shape { $(
            pub const $id: &str = stringify!($id);
        )* }
    };
}
vanilla_shapes!(
    SQUARE,
    OCTAGON,
    THRUSTER,
    CANNON,
    MISSILE,
    RECT,
    HEXAGON,
    TRI,
    COMMAND,
    SENSOR,
    WING,
    ADAPTER,
    PENTAGON,
    RHOMBUS_72_108,
    RHOMBUS_36_144,
    THRUSTER_PENT,
    DISH_WEAPON,
    DISH_THRUSTER,
    RIGHT_TRI,
    RECT_LAUNCHER,
    RECT_CANNON,
    RECT_CANNON_BOOST,
    RECT_LONG,
    ISOTRI_72,
    ISOTRI_36,
    RIGHT_TRI2L,
    RIGHT_TRI2R,
    SEED_1,
    SEED_2,
    SEED_3,
    SEED_4,
    RECT_LONG_NARROW,
    RECT_LAUNCHER1,
    RIGHT_TRI_22_5L,
    RIGHT_TRI_22_5R,
    DISH_MISSILE,
    RECT_ROOT,
    GEM_1,
    GEM_2,
    GEM_3,
    GEM_4,
    ISOTRI_25,
    ISOTRI_25_MISSILE,
    ISOTRI_13,
    ISOTRI_13_MISSILE,
    ISOTRI_6,
    HEPTAGON_LAUNCHER,
    HEPTAGON,
    GEM_2_LAUNCHER,
    GEM_3_LAUNCHER,
    GEM_4_LAUNCHER,
    RECT_QUARTER,
    ISOTRI_3,
    ISOTRI_25_WEAPON,
    NONAGON,
    ISOTRI_80,
    THRUSTER_RECT,
    SQUARE_HALF,
    SQUARE_LAUNCHER,
    SQUARE_MISSILE,
    RIGHT_TRI_30L,
    RIGHT_TRI_30R,
    OCTAGON_1,
    SQUARE_1,
    CANNON2,
    RECT_V1,
    MISSILE_LAUNCHER,
    MISSILE_SHORT,
    COMMAND_MISSILE,
);
