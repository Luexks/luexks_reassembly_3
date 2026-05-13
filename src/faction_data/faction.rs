use crate::prelude::*;

struct_macro!(Faction {
    name: QuoteString,
    playable: i32,
    start: QuoteString,
    primaries: i32,
    color0: Don,
    color1: Don,
    color2: Don,
    explosionColor0: Don,
    explosionColor1: Don,
    thrustSFX: i32,
    aiflags: CommandFlags,
});
impl Faction {
    pub fn new(
        name: impl Into<QuoteString>,
        playable: i32,
        start: impl Into<QuoteString>,
        aiflags: CommandFlags,
    ) -> Self {
        FACTION
            .name(name)
            .playable(playable)
            .start(start)
            .aiflags(aiflags)
    }
    pub fn new_1_colour(
        name: impl Into<QuoteString>,
        playable: i32,
        start: impl Into<QuoteString>,
        aiflags: CommandFlags,
        color0: impl Into<Don>,
    ) -> Self {
        Self::new(name, playable, start, aiflags)
            .primaries(1)
            .color0(color0)
    }
    pub fn new_2_colour(
        name: impl Into<QuoteString>,
        playable: i32,
        start: impl Into<QuoteString>,
        aiflags: CommandFlags,
        color0: impl Into<Don>,
        color1: impl Into<Don>,
    ) -> Self {
        Self::new(name, playable, start, aiflags)
            .primaries(2)
            .color0(color0)
            .color1(color1)
    }
    pub fn new_3_colour(
        name: impl Into<QuoteString>,
        playable: i32,
        start: impl Into<QuoteString>,
        aiflags: CommandFlags,
        color0: impl Into<Don>,
        color1: impl Into<Don>,
        color2: impl Into<Don>,
    ) -> Self {
        Self::new(name, playable, start, aiflags)
            .primaries(3)
            .color0(color0)
            .color1(color1)
            .color2(color2)
    }
}
