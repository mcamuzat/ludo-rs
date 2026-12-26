use ludo_core::conformance::check;
use tatamidoku::{Config, Level, Size, Tatamidoku};

fn conforms(size: Size, games: usize) {
    for level in [Level::Easy, Level::Normal, Level::Hard] {
        let seed = 10 * size as u64 + level as u64;
        check::<Tatamidoku>(&Config { level, size }, 1, games, seed);
    }
}

#[test]
fn small_grids_conform() {
    conforms(Size::Side6, 10);
    conforms(Size::Side8, 5);
    conforms(Size::Side9, 5);
}

#[test]
fn large_grids_conform() {
    conforms(Size::Side10, 2);
    conforms(Size::Side12, 2);
    conforms(Size::Side15, 1);
}
