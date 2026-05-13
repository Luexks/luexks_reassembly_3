use crate::prelude::*;

struct_macro!(Laser {
    pulsesPerSec: Don,
    pulsesPerBurst: i32,
    explosive: Explosive,
    pulseAvailability: Don,
    decay: Don,
    power: Don,
    width: Don,
    damage: Don,
    color: Don,
    range: Don,
    explodeRadius: Don,
    immobilizeForce: Don,
    linearForce: Don,
    burstyness: Don,
});
