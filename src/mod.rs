use std::fmt::Display;
use std::fs::*;
use std::io::Write;
use std::path::*;

use crate::prelude::*;

pub const BLOCKS: &str = "blocks.lua";
pub const SHAPES: &str = "shapes.lua";
pub const FACTIONS: &str = "factions.lua";
pub const REGIONS: &str = "regions.lua";
pub const SHIPS: &str = "ships";

#[derive(Default, Clone)]
pub struct Mod {
    pub name: String,
    pub path: PathBuf,
    pub blocks: Option<Blocks>,
    pub shapes: Option<Shapes>,
    pub factions: Option<Factions>,
    pub regions: Option<Region>,
}
some_setters!(Mod {
    blocks: Blocks,
    shapes: Shapes,
    factions: Factions,
    regions: Region,
});
impl Mod {
    pub fn new(user: &str, name: &str) -> Self {
        Self {
            path: mod_path(user, name),
            name: name.to_string(),
            ..Default::default()
        }
    }
    pub fn write(&self) {
        if !self.path.exists() {
            create_dir(&self.path).unwrap();
        }
        write_file(&self.path, BLOCKS, &self.blocks);
        write_file(&self.path, SHAPES, &self.shapes);
        write_file(&self.path, FACTIONS, &self.factions);
        write_file(&self.path, REGIONS, &self.regions);
    }
}
pub fn mod_path(user: &str, name: &str) -> PathBuf {
    Path::new(&format!(
        "C:/users/{}/Saved Games/Reassembly/mods/{}",
        user, name
    ))
    .into()
}
pub fn write_file(mod_path: &Path, file_name: &str, contents: &Option<impl Display>) {
    let Some(contents) = contents else {
        return;
    };
    let file_path = mod_path.join(file_name);
    if file_path.exists() {
        remove_file(&file_path).unwrap();
    }
    let mut file = File::create(&file_path).unwrap();
    file.write_all(contents.to_string().as_bytes()).unwrap();
}
