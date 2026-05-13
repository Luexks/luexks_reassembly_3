#[macro_export]
macro_rules! raw_tools_macro {
    ($struct:ident) => {
        use std::fs::*;
        impl $struct {
            pub fn raw_file(self, path: &str) -> Self {
                self.raw_str(&raw_tools_import!(path))
            }
            pub fn raw_str(mut self, s: &str) -> Self {
                let raw = self.raw.get_or_insert_default();
                if raw.is_empty() {
                    raw.push(' ');
                }
                raw.push_str(s);
                self
            }
        }
    };
}
#[macro_export]
macro_rules! raw_tools_import {
    ($path:expr) => {
        read_to_string($path).expect("Could not read file")
    };
}
