use cloches_sifflets::{ClochesSifflets, Config, Size};
use ludo_core::conformance::check;

#[test]
fn every_grid_conforms() {
    for size in [Size::Small, Size::Medium, Size::Large] {
        check::<ClochesSifflets>(&Config { size }, 1, 20, size as u64);
    }
}
