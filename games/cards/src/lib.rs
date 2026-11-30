//! Card games, most of them played with a French-suited pack (`deck.rs`);
//! Hattrick, David & Goliath, Cobras, Crisps! and Gachapon Trick have their
//! own; Nein Nimmt! uses the stripped pack of 36. Rules and their sources: RULES.md.

pub mod cobras;
pub mod collusion;
pub mod crisps;
pub mod david_goliath;
pub mod deck;
pub mod gachapon;
pub mod hattrick;
pub mod lamarckian;
pub mod nein_nimmt;
pub mod president;

pub use cobras::Cobras;
pub use collusion::Collusion;
pub use crisps::Crisps;
pub use david_goliath::DavidGoliath;
pub use gachapon::Gachapon;
pub use hattrick::Hattrick;
pub use lamarckian::Lamarckian;
pub use nein_nimmt::NeinNimmt;
pub use president::President;

/// Ranks from scores (0: first); equal scores share a rank.
pub fn standings<T: PartialOrd + Copy>(scores: &[T]) -> Vec<u8> {
    scores
        .iter()
        .map(|&mine| scores.iter().filter(|&&theirs| theirs > mine).count() as u8)
        .collect()
}
