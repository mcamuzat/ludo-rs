//! The twelve cards and how one round of a duel resolves.

use serde::{Deserialize, Serialize};

/// Lives at the start of a duel, and the most one can have.
pub const LIVES: i32 = 10;
/// A duel stops after this many rounds.
pub const ROUNDS: u8 = 8;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Card {
    Brute,
    Rempart,
    Elan,
    Riposte,
    Echo,
    Sangsue,
    Poison,
    Voleur,
    Pacte,
    Patience,
    Esquive,
    Sablier,
}

pub const CARDS: [Card; 12] = [
    Card::Brute,
    Card::Rempart,
    Card::Elan,
    Card::Riposte,
    Card::Echo,
    Card::Sangsue,
    Card::Poison,
    Card::Voleur,
    Card::Pacte,
    Card::Patience,
    Card::Esquive,
    Card::Sablier,
];

/// Attack and shield.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Stats {
    pub attack: i32,
    pub shield: i32,
}

impl Card {
    /// The values printed on the card.
    pub fn printed(self) -> Stats {
        let (attack, shield) = match self {
            Card::Brute => (5, 0),
            Card::Rempart => (1, 4),
            Card::Elan => (2, 2),
            Card::Riposte => (0, 3),
            Card::Echo => (0, 0),
            Card::Sangsue => (1, 2),
            Card::Poison => (2, 0),
            Card::Voleur => (0, 3),
            Card::Pacte => (5, 2),
            Card::Patience => (0, 1),
            Card::Esquive => (2, 0),
            Card::Sablier => (2, 3),
        };
        Stats { attack, shield }
    }

    /// Its values once played, given each side's previous card.
    pub fn in_play(self, mine: Option<Card>, theirs: Option<Card>) -> Stats {
        let mut stats = self.printed();
        match self {
            Card::Elan if mine.is_some_and(|c| c.printed().attack <= 1) => stats.attack += 1,
            Card::Echo => {
                if let Some(card) = mine {
                    stats = card.printed();
                }
            }
            Card::Voleur => stats.attack = theirs.map_or(0, |c| c.printed().attack),
            _ => {}
        }
        if mine == Some(Card::Patience) {
            stats.attack += 3;
        }
        stats
    }
}

/// The cards of `deck` that may be played: not the one played last round,
/// still on the table, unless it is Sablier.
pub fn playable(deck: &[Card], previous: Option<Card>) -> Vec<Card> {
    deck.iter()
        .copied()
        .filter(|&c| Some(c) != previous || c == Card::Sablier)
        .collect()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Resolved {
    pub stats: [Stats; 2],
    /// Lives after the round; both may be zero or less.
    pub lives: [i32; 2],
}

/// Both cards take effect at once.
pub fn resolve(cards: [Card; 2], previous: [Option<Card>; 2], lives: [i32; 2]) -> Resolved {
    let stats = [
        cards[0].in_play(previous[0], previous[1]),
        cards[1].in_play(previous[1], previous[0]),
    ];
    // What each side's attack gets through the other's shield.
    let through = [0, 1].map(|i| {
        let j = 1 - i;
        if cards[j] == Card::Esquive && stats[i].attack >= 4 {
            0
        } else {
            (stats[i].attack - stats[j].shield).max(0)
        }
    });
    let after = [0, 1].map(|i| {
        let j = 1 - i;
        let mut life = lives[i] - through[j];
        // Unblockable damage.
        if cards[j] == Card::Poison {
            life -= 2;
        }
        if cards[j] == Card::Riposte && through[i] == 0 {
            life -= 1;
        }
        if cards[i] == Card::Pacte {
            life -= 2;
        }
        if cards[i] == Card::Sangsue && through[i] > 0 {
            life += 3;
        }
        life.min(LIVES)
    });
    Resolved {
        stats,
        lives: after,
    }
}

/// `rounds` rounds have been played: is the duel over?
pub fn finished(lives: [i32; 2], rounds: u8) -> bool {
    lives.iter().any(|&l| l <= 0) || rounds >= ROUNDS
}
