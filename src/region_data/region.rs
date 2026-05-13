use crate::prelude::*;

struct_macro!(Region {
    ident: i32,
    color: Don,
    faction: i32,
    count: i32,
    position: Do2,
    radius: Do2,
    r#type: i32,
    fleets: Fleets,
    fleetCount: Do2,
    fleetFraction: Don,
    fortress: Fortress,
    fortressCount: Do2,
    fortressRadius: Do2,
    unique: Unique,
    uniqueFraction: Don,
    ambient: i32,
    asteroidDensity: Do2,
    asteroidSize: Do2,
    asteroidFlags: AsteroidFlags,
    subregions: Subregions
});
impl Region {
    pub fn new(
        id: i32,
        color: impl Into<Don>,
        count: i32,
        position: impl Into<Do2>,
        radius: impl Into<Do2>,
        r#type: i32,
    ) -> Self {
        REGION
            .ident(id)
            .faction(id)
            .color(color)
            .count(count)
            .position(position)
            .radius(radius)
            .r#type(r#type)
    }
}
