use luexks_reassembly_3::prelude::*;

#[test]
fn block_test() {
    let b = Block::default()
        .features(ALWAYSFIRE | PALETTE)
        .cannon(
            Cannon::default()
                .damage(5.0)
                .color("ffffff"),
        )
        .command(Command::default().flags(CommandFlags::NONE))
        .raw("shroud={}");
    println!("{}", b);
}
