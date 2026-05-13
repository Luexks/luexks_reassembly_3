#[macro_export]
macro_rules! impl_display {
    ( $name:ident { $( $field:ident ),* $(,)? } ) => {
        use std::fmt::*;
        impl Display for $name {
            fn fmt(&self, f: &mut Formatter) -> Result {
                let mut s = String::new();
                impl_display_body!(self, s, { $(
                    $field,
                )*});
                write!(f, "{}", sbrace(s))
            }
        }
    };
}
#[macro_export]
macro_rules! impl_display_body {
    ( $self:expr, $s:expr, { $( $field:ident ),* $(,)? } ) => {
        $(
            display_option!($self, $s, $field);
        )*
    };
}
#[macro_export]
macro_rules! display_option {
    ( $self:expr, $s:expr, $field:ident ) => {
        if let Some($field) = &$self.$field {
            if !$s.is_empty() {
                $s.push(' ');
            }
            $s.push_str(field_string!($field));
            $s.push('=');
            $s.push_str(&$field.to_string());
        }
    };
}
#[macro_export]
macro_rules! field_string {
    (r#type) => {
        "type"
    };
    ($field:ident) => {
        stringify!($field)
    };
}

pub fn brace(s: String) -> String {
    format!("{{{}}}", s)
}
pub fn sbrace(s: String) -> String {
    format!("{{ {} }}", s)
}
pub fn nlbrace(s: String, indent: usize) -> String {
    let mut s2 = String::new();
    s2.push_str(&tab(indent));
    s2.push('{');
    s2.push('\n');
    s2.push_str(&s);
    s2.push('\n');
    s2.push_str(&tab(indent));
    s2.push('}');
    s2
}
pub fn tab(indent: usize) -> String {
    let mut s = String::new();
    (0..indent).for_each(|_| {
        s.push_str("    ");
    });
    s
}
