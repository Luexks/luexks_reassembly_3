use crate::prelude::*;
use std::env;
use std::fs::copy;
use std::fs::create_dir;
use std::fs::remove_file;
use std::path::Path;
use std::path::PathBuf;

pub const PROJECT_SHIP_FOLDER_NAME: &str = "ships";
pub const PROJECT_UNUSED_SHIP_FOLDER_NAME: &str = "unused";

#[derive(Clone, Copy, self::Debug)]
pub enum ShipManagementSetting {
    DoNothing,
    OverwriteModShipsWithProjectShips,
    OverwriteProjectShipsWithModShips,
    SkipExistingAppendModShipsWithProjectShips,
    SkipExistingAppendProjectShipsWithModShips,
    ReplaceExistingAppendModShipsWithProjectShips,
    ReplaceExistingAppendProjectShipsWithModShips,
}

impl ModTool {
    pub fn set_ship_management_setting_without_cl_argument(
        &mut self,
        ship_management_setting: ShipManagementSetting,
    ) {
        self.ship_management_setting_without_cl_argument = ship_management_setting;
    }
    pub fn ship_management_tool(&mut self, cargo_manifest_dir: &str) {
        use ShipManagementSetting::*;
        let ship_management_setting = match env::args().nth(1).as_deref() {
            Some("0") => DoNothing,
            Some("1") => OverwriteModShipsWithProjectShips,
            Some("2") => OverwriteProjectShipsWithModShips,
            Some("3") => SkipExistingAppendModShipsWithProjectShips,
            Some("4") => SkipExistingAppendProjectShipsWithModShips,
            Some("5") => ReplaceExistingAppendModShipsWithProjectShips,
            Some("6") => ReplaceExistingAppendProjectShipsWithModShips,
            _ => self.ship_management_setting_without_cl_argument,
        };
        println!(
            "Executing ship management tool with setting {:?}",
            ship_management_setting
        );
        match ship_management_setting {
            DoNothing => (),
            OverwriteModShipsWithProjectShips => {
                let (project_ship_folder_path, _project_unused_ship_folder_path) =
                    self.project_ship_folder_tool(cargo_manifest_dir);
                let mod_ship_folder_path = self.mod_ship_folder_tool();
                delete_files(&mod_ship_folder_path);
                copy_files(project_ship_folder_path, mod_ship_folder_path);
            }
            OverwriteProjectShipsWithModShips => {
                let (project_ship_folder_path, _project_unused_ship_folder_path) =
                    self.project_ship_folder_tool(cargo_manifest_dir);
                let mod_ship_folder_path = self.mod_ship_folder_tool();
                delete_files(&project_ship_folder_path);
                copy_files(mod_ship_folder_path, project_ship_folder_path);
            }
            SkipExistingAppendModShipsWithProjectShips => {
                let (project_ship_folder_path, _project_unused_ship_folder_path) =
                    self.project_ship_folder_tool(cargo_manifest_dir);
                let mod_ship_folder_path = self.mod_ship_folder_tool();
                copy_files_skip_existing(project_ship_folder_path, mod_ship_folder_path);
            }
            SkipExistingAppendProjectShipsWithModShips => {
                let (project_ship_folder_path, _project_unused_ship_folder_path) =
                    self.project_ship_folder_tool(cargo_manifest_dir);
                let mod_ship_folder_path = self.mod_ship_folder_tool();
                copy_files_skip_existing(mod_ship_folder_path, project_ship_folder_path);
            }
            ReplaceExistingAppendModShipsWithProjectShips => {
                let (project_ship_folder_path, _project_unused_ship_folder_path) =
                    self.project_ship_folder_tool(cargo_manifest_dir);
                let mod_ship_folder_path = self.mod_ship_folder_tool();
                copy_files_replace_existing(project_ship_folder_path, mod_ship_folder_path);
            }
            ReplaceExistingAppendProjectShipsWithModShips => {
                let (project_ship_folder_path, _project_unused_ship_folder_path) =
                    self.project_ship_folder_tool(cargo_manifest_dir);
                let mod_ship_folder_path = self.mod_ship_folder_tool();
                copy_files_replace_existing(mod_ship_folder_path, project_ship_folder_path);
            }
        }
    }
    fn project_ship_folder_tool(&mut self, cargo_manifest_dir: &str) -> (PathBuf, PathBuf) {
        let project_ship_folder_path = Path::new(cargo_manifest_dir)
            .to_path_buf()
            .join(PROJECT_SHIP_FOLDER_NAME);
        let project_unused_ship_folder_path =
            project_ship_folder_path.join(PROJECT_UNUSED_SHIP_FOLDER_NAME);
        if !project_ship_folder_path.exists() {
            create_dir(&project_ship_folder_path).unwrap();
            println!(" - Created {project_ship_folder_path:?}");
        }
        if !project_unused_ship_folder_path.exists() {
            create_dir(&project_unused_ship_folder_path).unwrap();
            println!(" - Created {project_unused_ship_folder_path:?}");
        }
        (project_ship_folder_path, project_unused_ship_folder_path)
    }
    fn mod_ship_folder_tool(&self) -> PathBuf {
        let mod_ship_folder_path = self.r#mod.path.join(SHIPS);
        if !mod_ship_folder_path.exists() {
            create_dir(&mod_ship_folder_path).unwrap();
            println!(" - Created {mod_ship_folder_path:?}");
        }
        mod_ship_folder_path
    }
}

fn delete_files(path_buf: impl AsRef<Path>) {
    path_buf.as_ref().read_dir().unwrap().for_each(|entry| {
        let entry = entry.unwrap();
        let file_type = entry.file_type().unwrap();
        if file_type.is_file() {
            let path = entry.path();
            remove_file(&path).unwrap();
            println!(" - Deleted {path:?}");
        }
    });
}

fn copy_files(from: impl AsRef<Path>, to: impl AsRef<Path>) {
    from.as_ref().read_dir().unwrap().for_each(|entry| {
        let entry = entry.unwrap();
        let file_type = entry.file_type().unwrap();
        if file_type.is_file() {
            let from_path = entry.path();
            let to_path = to.as_ref().join(entry.file_name());
            copy(&from_path, &to_path).unwrap();
            println!(" - Copied {from_path:?} to {to_path:?}");
        }
    });
}

fn copy_files_skip_existing(from: impl AsRef<Path>, to: impl AsRef<Path>) {
    from.as_ref().read_dir().unwrap().for_each(|entry| {
        let entry = entry.unwrap();
        let file_type = entry.file_type().unwrap();
        if file_type.is_file() {
            let from_path = entry.path();
            let to_path = to.as_ref().join(entry.file_name());
            if to_path.exists() {
                println!(" - (Skip Existing Setting) Did not copy {from_path:?} to {to_path:?}");
            } else {
                copy(&from_path, &to_path).unwrap();
                println!(" - Copied {from_path:?} to {to_path:?}");
            }
        }
    });
}

fn copy_files_replace_existing(from: impl AsRef<Path>, to: impl AsRef<Path>) {
    from.as_ref().read_dir().unwrap().for_each(|entry| {
        let entry = entry.unwrap();
        let file_type = entry.file_type().unwrap();
        if file_type.is_file() {
            let from_path = entry.path();
            let to_path = to.as_ref().join(entry.file_name());
            let will_overwrite = to_path.exists();
            copy(&from_path, &to_path).unwrap();
            if will_overwrite {
                println!(" - {from_path:?} overwrote {to_path:?}");
            } else {
                println!(" - Copied {from_path:?} to {to_path:?}");
            }
        }
    });
}
