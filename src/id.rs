pub fn id(id: &mut i32) -> i32 {
    *id += 1;
    *id - 1
}
pub fn id_extends(id: &mut i32, extends: &mut i32) -> i32 {
    *extends = *id;
    *id += 1;
    *id - 1
}
