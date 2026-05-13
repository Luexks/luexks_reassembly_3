macro_rules! none_const_macro {
    ( $( $name:ident $const:ident ),* $(,)? ) => {
        #[macro_export]
        macro_rules! none_const { $(
            ($name { $$( $$field:ident ),* $$(,)? } ) => {
                none_const_body!($name $const { $$( $$field ),* } );
            };
        )* }
    }
}
none_const_macro!(
    Block BLOCK,
    Cannon CANNON_,
    Shroud SHROUD,
    Shield SHIELD_,
    Laser LASER_,
    CannonBoost CANNON_BOOST_,
    Command COMMAND_,
    Faction FACTION,
    Region REGION,
    ShroudLayer SHROUD_LAYER,
);
// #[macro_export]
// macro_rules! none_const {
//     (Cannon { $( $field:ident ),* $(,)? } ) => {
//         none_const_body!(Cannon CANNON { $( $field:ident )* } );
//     };
// }
#[macro_export]
macro_rules! none_const_body {
    ($name:ident $const:ident { $( $field:ident ),* $(,)? } ) => {
        pub const $const: $name = $name { $(
            $field: None,
        )* };
    };
}
