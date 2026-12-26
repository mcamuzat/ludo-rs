use ludo_core::conformance::check;
use renards_menteurs::{Config, Level, RenardsMenteurs, Size};

#[test]
fn every_grid_conforms() {
    for size in [Size::Small, Size::Medium, Size::Large] {
        for level in [Level::Easy, Level::Medium, Level::Hard] {
            let seed = 10 * size as u64 + level as u64;
            check::<RenardsMenteurs>(&Config { level, size }, 1, 30, seed);
        }
    }
}
