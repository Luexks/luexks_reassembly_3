use std::fs::*;

pub fn file_tool(path: &str) -> String {
    read_to_string(path).unwrap_or_else(|_| {
        println!("Creating {}", path);
        File::create_new(path).expect(&format!("Could not create {}", path));
        String::new()
    })
}
pub fn shroud_path(path: &str) -> String {
    format!("shrouds/{}.lua", path)
}
pub fn shape_path(path: &str) -> String {
    format!("shapes/{}.lua", path)
}
pub fn frag_path(path: &str) -> String {
    format!("frags/{}.lua", path)
}
pub fn shroud_file_tool(path: &str) -> String {
    file_tool(&shroud_path(path))
}
pub fn shape_file_tool(path: &str) -> String {
    file_tool(&shape_path(path))
}
pub fn frag_file_tool(path: &str) -> String {
    file_tool(&frag_path(path))
}
#[macro_export]
macro_rules! shroud_file_macro {
    ( $( $name:ident )* ) => { $(
        let $name = &shroud_file_tool(stringify!($name));
    )* };
}
#[macro_export]
macro_rules! shape_file_macro {
    ( $( $name:ident )* ) => { $(
        let $name = &shape_file_tool(stringify!($name));
    )* };
}
#[macro_export]
macro_rules! frag_file_macro {
    ( $( $name:ident )* ) => { $(
        let $name = &frag_file_tool(stringify!($name));
    )* };
}
