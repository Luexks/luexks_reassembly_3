#![feature(macro_metavar_expr)]
#![allow(non_snake_case)]
#![allow(non_camel_case_types)]
#![allow(non_upper_case_globals)]
#![feature(generic_const_exprs)]
#![feature(iter_map_windows)]

pub mod alpha;
pub mod block_data;
pub mod color_def;
pub mod display;
pub mod display_oriented_math;
pub mod faction_data;
pub mod flags;
pub mod id;
pub mod r#mod;
pub mod mod_tool;
pub mod none_const;
pub mod quote_string;
pub mod region_data;
pub mod setters;
pub mod shape_data;
pub mod struct_macro;

pub mod prelude {
    pub use crate::alpha::*;
    pub use crate::block_data::prelude::*;
    pub use crate::display::*;
    pub use crate::display_oriented_math::Don;
    pub use crate::display_oriented_math::*;
    pub use crate::faction_data::prelude::*;
    pub use crate::r#mod::*;
    pub use crate::mod_tool::prelude::*;
    pub use crate::quote_string::*;
    pub use crate::region_data::prelude::*;
    pub use crate::shape_data::prelude::*;
    pub use crate::*;
    pub use derive_more::*;
    pub use id::*;
    pub use std::iter::once;

    pub use std::f32::consts::{FRAC_1_SQRT_2, FRAC_PI_2, FRAC_PI_4, PI, SQRT_2, TAU};
    pub const pi: Don = Don(Num::pi, Vec::new());
    pub const negpi: Don = Don(Num::negpi, Vec::new());
    pub const tau: Don = Don(Num::tau, Vec::new());
    pub const negtau: Don = Don(Num::negtau, Vec::new());
    pub const inf: Don = Don(Num::inf, Vec::new());
    pub const neginf: Don = Don(Num::neginf, Vec::new());
    pub const nan: Don = Don(Num::nan, Vec::new());
    pub const negnan: Don = Don(Num::negnan, Vec::new());
}
