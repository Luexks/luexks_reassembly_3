#[macro_export]
macro_rules! some_setters {
    ( $struct:ident { $( $field:ident: $type:ty),* $(,)? } ) => {
        impl $struct { $(
            pub fn $field(mut self, $field: impl Into<$type>) -> Self {
                self.$field = Some($field.into());
                self
            }
        )* }
    };
}

#[macro_export]
macro_rules! some_setters_with_pasted_boilerplate {
    ( $struct:ident { $( pub $field:ident: Option<$type:ty>),* $(,)? } ) => {
        some_setters!( $struct { $(
            $field: $type,
        )* });
    };
}

#[macro_export]
macro_rules! some_box_setters {
    ( $struct:ident { $( $field:ident: $type:ty),* $(,)? } ) => {
        impl $struct { $(
            pub fn $field(mut self, $field: impl Into<$type>) -> Self {
                self.$field = Some(Box::new($field.into()));
                self
            }
        )* }
    };
}
