use luexks_reassembly_3::{mod_tool::shape_tools::rhombus_tool::rhom_tool, prelude::*};

#[test]
fn mod_tool_test() {
    const NAME: &str = "LuexksReassembly3Test";
    const ID: i32 = 89;
    let mut mod_tool = ModTool::new("ALX", NAME, 17000, 2100000);
    mod_tool.single_region_behaviour = true;
    mod_tool.region(Region::new(ID, "FFFF00", 3, (0.1, 0.6), (0.05, 0.1), 2));
    mod_tool.faction(
        ID,
        Faction::new_2_colour(NAME, 2, "", WANDER, "FFFF00", "FFFFFF"),
    );
    mod_tool.shape_scale(10);
    mod_tool.port_spacing(10);
    let square = mod_tool.rectangle_tool([
        (10, 10),
        (20, 20),
        (30, 30),
        (40, 40),
    ]);
    let rect_long = mod_tool.rectangle_tool([
        (20, 10),
        (30, 10),
        (40, 10),
        (40, 20),
        (60, 20),
        (80, 20),
    ]);
    let pi_rect = mod_tool.rectangle_tool([
        (pi, pi),
        (pi, pi * 2),
        (pi, pi * 3),
        (pi, pi * 4),
    ]);
    let (right_tri_l, right_tri_r) = mod_tool.right_tri_tool([
        (5, 5),
        (10, 5),
        (15, 5),
        (20, 5),
        (10, 10),
        (20, 10),
        (30, 10),
        (40, 10),
        (20, 20),
        (40, 20),
        (60, 20),
        (80, 20),
    ]);
    let octagon = mod_tool.regular_polygon_tool(8, 4, true, 0, PortFlags::none());
    let hexagon = mod_tool.regular_polygon_tool(6, 4, true, 0, PortFlags::none());
    let hexagon90 = mod_tool.regular_polygon_tool(6, 4, true, 90, PortFlags::none());
    let pentagon = mod_tool.regular_polygon_tool(5, 4, true, 0, PortFlags::none());
    let pentagon180 = mod_tool.regular_polygon_tool(5, 4, true, 180, PortFlags::none());
    let adapter = mod_tool.grid_adapter_tool(5, PortFlags::none());
    let octagon_scales = mod_tool.get_scales(&octagon);
    let octagon_adapter = mod_tool.adapter_tool_sym(octagon_scales, 4, 5, PortFlags::none());
    let rhom_2_3 = mod_tool.rhom_tool(2, 3, true, 4, PortFlags::none());
    let rhom_2_3_scales = rhom_tool(
        2,
        3,
        true,
        5,
        PortFlags::none(),
        mod_tool.shape_scale,
        mod_tool.shape_scale,
    );
    let curve = mod_tool.curve_tool_sym(8, 8, false, PortFlags::none());
    let negative_curve = mod_tool.curve_tool_sym(8, 8, true, PortFlags::none());
    let curve_segment = mod_tool.curve_segment_tool(8, 8, true, PortFlags::none());
    let (rhom_2_3_adapter_l, rhom_2_3_adapter_r) =
        mod_tool.adapter_tool_asym(rhom_2_3_scales, 0, 1, PortFlags::none());
    let isotri_36 = mod_tool.isotri_tool(36, 4, true, PortFlags::none());
    let (parallelogram_l, parallelogram_r) = mod_tool.parallelogram_tool(
        1,
        3,
        [
            (10., 5. * SQRT_2),
            (20., 5. * SQRT_2),
            (30., 5. * SQRT_2),
            (40., 5. * SQRT_2),
        ],
        PortFlags::none(),
    );
    color_def!(
        fillColor "FFFFFF",
        fillColor1 "FFFF00",
    );
    let [
        hull,
        painted_hull,
        armor,
    ] = mod_tool.hull_tool(
        [
            BLOCK
                .name("Hull")
                .group(ID)
                .fillColor(fillColor)
                .fillColor1(fillColor1),
            BLOCK.name("Painted Hull"),
            BLOCK.name("Armor"),
        ],
        &[
            &square,
            &rect_long,
            &adapter,
            &pi_rect,
            &right_tri_l,
            &right_tri_r,
            &octagon,
            &octagon_adapter,
            &hexagon,
            &hexagon90,
            &pentagon,
            &pentagon180,
            &rhom_2_3,
            &rhom_2_3_adapter_l,
            &rhom_2_3_adapter_r,
            &isotri_36,
            &curve,
            &negative_curve,
            &curve_segment,
            &parallelogram_l,
            &parallelogram_r,
        ],
    );
    mod_tool.extends(
        hull,
        BLOCK
            .name("Command")
            .features(COMMAND | ASSEMBLER)
            .shape(Shape::COMMAND),
    );
    mod_tool.extends(
        painted_hull,
        BLOCK
            .name("Gunnerator")
            .features(CANNON | TURRET)
            .turretSpeed(deg(720))
            .shape(Shape::RECT_LONG)
            .scale(2)
            .cannon(
                CANNON_
                    .damage(50)
                    .roundsPerSec(5)
                    .color("FFFFFF")
                    .range(1000)
                    .muzzleVel(2000),
            ),
    );
    mod_tool.variants_extends::<2>(
        armor,
        [
            BLOCK
                .name("Dakkanator")
                .features(CANNON | TURRET)
                .turretSpeed(deg(360))
                .cannon(
                    CANNON_
                        .damage(5)
                        .roundsPerSec(30)
                        .color("FFFFFF")
                        .range(1000)
                        .muzzleVel(1000),
                ),
            BLOCK
                .scale(2)
                .cannon(
                    CANNON_
                        .damage(10)
                        .roundsPerSec(30)
                        .color("FFFFFF")
                        .range(1000)
                        .muzzleVel(1000),
                ),
        ],
    );
    mod_tool.block(
        BLOCK
            .group(ID)
            .raw_file("tests/glam_beam_cannon.lua")
            .raw_file("tests/glam_beam_shroud.lua"),
    );
    mod_tool.write();
}
