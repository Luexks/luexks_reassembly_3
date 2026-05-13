#[macro_export]
macro_rules! struct_macro {
    ( $name:ident { $( $field:ident: $type:ty ),* $(,)? } ) => {
        #[derive(Default, Clone)]
        pub struct $name { $(
            pub $field: Option<$type>,
        )* }
        some_setters!( $name { $(
            $field: $type,
        )* });
        impl_display!( $name { $(
            $field,
        )* });
        none_const!( $name { $(
            $field,
        )* });
    };
}
