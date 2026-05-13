#[macro_export]
macro_rules! color_def {
    ( $( $name:ident $color:expr ),* $(,)? ) => { $(
        const $name: &str = $color;
    )* };
}
