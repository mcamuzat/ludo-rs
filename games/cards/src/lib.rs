//! Card games, most of them played with a French-suited pack (`deck.rs`);
//! Hattrick, David & Goliath, Cobras, Crisps!, Gachapon Trick, Inflation! and
//! American Bookshop have their own, Hodge Podge Dodgeball too (1–13, Ringers,
//! All-Stars), Auf falscher Fährte too (0–12, jokers),
//! Diamonds too (1–15), Parade too (six colours of 0–10), Bargain Hunter too
//! (6 colors of 1–9 twice, Offers), Plotters Inc. too (four colours of 1–21);
//! Nein Nimmt! uses the stripped pack of 36. Rules and their sources: RULES.md.

pub mod bargain_hunter;
pub mod bookshop;
pub mod cobras;
pub mod collusion;
pub mod crisps;
pub mod david_goliath;
pub mod deck;
pub mod diamonds;
pub mod faehrte;
pub mod gachapon;
pub mod hattrick;
pub mod hodge_podge;
pub mod inflation;
pub mod lamarckian;
pub mod nein_nimmt;
pub mod parade;
pub mod plotters;
pub mod president;

pub use bargain_hunter::BargainHunter;
pub use bookshop::Bookshop;
pub use cobras::Cobras;
pub use collusion::Collusion;
pub use crisps::Crisps;
pub use david_goliath::DavidGoliath;
pub use diamonds::Diamonds;
pub use faehrte::Faehrte;
pub use gachapon::Gachapon;
pub use hattrick::Hattrick;
pub use hodge_podge::HodgePodge;
pub use inflation::Inflation;
pub use lamarckian::Lamarckian;
pub use nein_nimmt::NeinNimmt;
pub use parade::Parade;
pub use plotters::Plotters;
pub use president::President;

/// Ranks from scores (0: first); equal scores share a rank.
pub fn standings<T: PartialOrd + Copy>(scores: &[T]) -> Vec<u8> {
    scores
        .iter()
        .map(|&mine| scores.iter().filter(|&&theirs| theirs > mine).count() as u8)
        .collect()
}
