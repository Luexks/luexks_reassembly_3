#[macro_export]
macro_rules! flags {
    ( $name:ident { $($flag:ident),* $(,)? } ) => {
        #[derive(Default, Clone, Copy, BitOr, Deref, DerefMut)]
        pub struct $name(u128);
        $(
        // pub const $flag: $name = $name(1 << ${index()});
        flag_def!($flag, $name, ${index()});
        )*
        impl std::fmt::Display for $name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                let mut s = String::new();
                $(
                if self.0 & (1 << ${index()}) != 0 {
                    if !s.is_empty() {
                        s.push('|');
                    }
                    s.push_str(stringify!($flag));
                }
                )*
                write!(f, "{}", s)
            }
        }
        impl $name {
            pub const fn none() -> Self {
                Self(0)
            }
        $(
            pub const $flag: Self = $flag;
        )* }
    };
}
#[macro_export]
macro_rules! flag_def {
    (NONE, $name:ident, $index:expr) => {
        const NONE: $name = $name(1 << $index);
    };
    (LAUNCHER, $name:ident, $index:expr) => {
        const LAUNCHER: $name = $name(1 << $index);
    };
    (ROOT, $name:ident, $index:expr) => {
        const ROOT: $name = $name(1 << $index);
    };
    ($flag:ident, $name:ident, $index:expr) => {
        pub const $flag: $name = $name(1 << $index);
    };
}
