use crate::prelude::*;
pub mod block_tools;
pub mod faction_tools;
pub mod file_tools;
pub mod raw_tools_macro;
pub mod region_tools;
pub mod shape_tools;
pub mod ship_tools;

pub mod prelude {
    pub use super::ModTool;
    pub use super::block_tools::prelude::*;
    // pub use super::faction_tools::prelude::*;
    // pub use super::region_tools::prelude::*;
    pub use super::file_tools::*;
    pub use super::shape_tools::prelude::*;
    pub use super::ship_tools::prelude::*;
}

pub struct ModTool {
    pub r#mod: Mod,
    pub base_block_id: i32,
    pub current_block_id: i32,
    pub base_shape_id: i32,
    pub current_shape_id: i32,
    pub single_region_behaviour: bool,
    pub shape_scale: f32,
    pub port_spacing: f32,
    pub ship_management_setting_without_cl_argument: ShipManagementSetting,
}
impl ModTool {
    pub fn new(user: &str, name: &str, base_block_id: i32, base_shape_id: i32) -> Self {
        Self {
            r#mod: Mod::new(user, name),
            base_block_id,
            current_block_id: base_block_id,
            base_shape_id,
            current_shape_id: base_shape_id,
            single_region_behaviour: true,
            shape_scale: 10.,
            port_spacing: 10.,
            ship_management_setting_without_cl_argument: ShipManagementSetting::DoNothing,
        }
    }
    pub fn write(&self) {
        println!("Writing mod at {}", self.r#mod.path.to_str().unwrap());
        self.r#mod.write();
    }
    pub fn shapes(&mut self) -> &mut Shapes {
        self.r#mod.shapes.get_or_insert_default()
    }
    pub fn set_block_id(&mut self, new_id: i32) {
        assert!(new_id > self.current_block_id);
        self.current_block_id = new_id;
    }
    pub fn set_shape_id(&mut self, new_id: i32) {
        assert!(new_id > self.current_shape_id);
        self.current_shape_id = new_id;
    }
}
