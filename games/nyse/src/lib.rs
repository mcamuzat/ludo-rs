//! NYSE (Ben Stanley, nestorgames 2010), sources and rules in RULES.md:
//! draw stock chips to push their colour's value up the board, play the
//! special markings hidden under them, and stop before a market bust.

mod determinize;
mod heuristics;
pub mod testing;
mod view;

pub use view::{ChipView, View};

use ludo_core::{Game, GameMeta, GameOption, Illegal, OptionKind, Outcome, Pending, Seat, Viewer};
use rand::seq::SliceRandom;
use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha8Rng;
use serde::{Deserialize, Serialize};

/// [R] Spots A to L. A marker pushed past L leaves the game.
pub const SPOTS: u8 = 12;
/// A marker's position once it has left the game.
pub const GONE: u8 = SPOTS;
/// [R] The gray chips of the valuation board, left to right: 1, 2, 3, 4,
/// 5, then the second 2.
pub const RULE_BOARD: [u8; 6] = [1, 2, 3, 4, 5, 2];

/// [R] The four industries.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Color {
    /// Chemicals.
    Blue,
    /// Technology.
    Black,
    /// Fossil fuels.
    Red,
    /// Foodstuffs.
    Green,
}

impl Color {
    pub const ALL: [Color; 4] = [Color::Blue, Color::Black, Color::Red, Color::Green];

    pub fn index(self) -> usize {
        self as usize
    }
}

/// [R] The marking under a stock chip.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Kind {
    Plain,
    /// Arrow ends: a marker moves two spots right.
    Speculation,
    /// Circles: draw two chips this turn.
    Aggressive,
    /// Arrows: trade a chip with another player.
    Swap,
}

/// [R] The 11 chips of one colour: 2 of each marking, 5 plain.
pub fn chips_of_a_color() -> Vec<Kind> {
    let mut chips = vec![Kind::Plain; 5];
    for kind in [Kind::Speculation, Kind::Aggressive, Kind::Swap] {
        chips.extend([kind, kind]);
    }
    chips
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Chip {
    pub color: Color,
    pub kind: Kind,
    /// The seats that have seen its marking (one bit each).
    pub seen: u16,
}

impl Chip {
    pub fn seen_by(&self, seat: Seat) -> bool {
        self.seen & (1 << seat.0) != 0
    }
}

/// [R] Advanced game: the gray chips may be laid in any order.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum BoardOrder {
    #[default]
    Standard,
    Random,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub board: BoardOrder,
}

/// `chip` and `give` are places in the mover's hand, which keeps the order
/// chips arrived in (seen by all).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Action {
    /// [R] 1. Take a chip from a supply pile (also each draw of an
    /// Aggressive Investment).
    Draw { color: Color },
    /// [R] 3. Discard a chip from a supply pile.
    Discard { color: Color },
    /// [R] 2. Play a Speculative Market chip: `color`'s marker moves two spots.
    Speculate { chip: u8, color: Color },
    /// [R] 2. Play an Aggressive Investment chip, then draw twice.
    Aggressive { chip: u8 },
    /// [R] 2. Play a Stock Swap chip: give `give`, take a `color` chip of `target`.
    Swap {
        chip: u8,
        give: u8,
        target: Seat,
        color: Color,
    },
    /// [R] The swap's victim picks which of its `color` chips it hands over.
    Surrender { chip: u8 },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Phase {
    Turn,
    /// [R] Aggressive Investment: the draws still to make this turn.
    Draws {
        left: u8,
    },
    /// [R] A swap waits for `victim` to pick one of its `color` chips.
    Surrender {
        victim: Seat,
        color: Color,
    },
    Over,
}

/// What everyone saw happen, for the table's log.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Event {
    Draw {
        seat: Seat,
        color: Color,
    },
    Discard {
        seat: Seat,
        color: Color,
    },
    /// `chip` is the colour of the chip played.
    Speculate {
        seat: Seat,
        chip: Color,
        color: Color,
    },
    Aggressive {
        seat: Seat,
        chip: Color,
    },
    Swap {
        seat: Seat,
        chip: Color,
        target: Seat,
        gave: Color,
        took: Color,
    },
    /// [R] A marker pushed past L: that colour is worth nothing.
    Crash {
        color: Color,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct State {
    pub config: Config,
    pub players: u8,
    /// The gray chips, left to right; spots 2k and 2k+1 sit by chip k.
    pub board: [u8; 6],
    /// Each colour's marker: a spot from 0 (A) to 11 (L), or `GONE`.
    pub markers: [u8; 4],
    /// The supply piles, face down; the last chip is drawn first.
    pub piles: [Vec<Kind>; 4],
    /// In the order the chips arrived.
    pub hands: Vec<Vec<Chip>>,
    /// Out of the game face down: the four valuation markers and the chips
    /// discarded from the supply.
    pub removed: Vec<Chip>,
    /// While a swap's victim chooses: the colour of the swap chip played
    /// and the chip offered.
    pub offered: Option<(Color, Chip)>,
    /// The active player; once the game is over, the last one.
    pub turn: Seat,
    pub phase: Phase,
    pub log: Vec<Event>,
}

impl State {
    pub fn n(&self) -> usize {
        usize::from(self.players)
    }

    pub fn next(&self, seat: Seat) -> Seat {
        Seat((seat.0 + 1) % self.players)
    }

    /// [R] What one chip of `color` is worth now, in millions.
    pub fn value(&self, color: Color) -> u32 {
        spot_value(&self.board, self.markers[color.index()])
    }

    /// [R] The hand's worth at the current values.
    pub fn worth(&self, seat: Seat) -> u32 {
        self.hands[seat.index()]
            .iter()
            .map(|c| self.value(c.color))
            .sum()
    }

    pub fn supply(&self) -> usize {
        self.piles.iter().map(Vec::len).sum()
    }

    pub fn is_over(&self) -> bool {
        self.phase == Phase::Over
    }

    /// [R] Most worth, then most chips, then the seat that would have
    /// played next. Never a tie.
    pub fn ranks(&self) -> Vec<u8> {
        let first = self.next(self.turn).0;
        let n = self.players;
        let key = |i: u8| {
            (
                self.worth(Seat(i)),
                self.hands[usize::from(i)].len(),
                std::cmp::Reverse((i + n - first) % n),
            )
        };
        (0..n)
            .map(|i| (0..n).filter(|&j| key(j) > key(i)).count() as u8)
            .collect()
    }

    pub fn pending_seat(&self) -> Option<Seat> {
        match self.phase {
            Phase::Turn | Phase::Draws { .. } => Some(self.turn),
            Phase::Surrender { victim, .. } => Some(victim),
            Phase::Over => None,
        }
    }

    fn open_piles(&self) -> impl Iterator<Item = Color> + '_ {
        Color::ALL
            .into_iter()
            .filter(|c| !self.piles[c.index()].is_empty())
    }

    /// The colours `seat` holds.
    pub fn holds(&self, seat: Seat, color: Color) -> bool {
        self.hands[seat.index()].iter().any(|c| c.color == color)
    }

    pub fn moves(&self, seat: Seat) -> Vec<Action> {
        if self.pending_seat() != Some(seat) {
            return Vec::new();
        }
        let mut out = Vec::new();
        match self.phase {
            Phase::Turn => {
                out.extend(self.open_piles().map(|color| Action::Draw { color }));
                out.extend(self.open_piles().map(|color| Action::Discard { color }));
                let hand = &self.hands[seat.index()];
                for (i, chip) in hand.iter().enumerate() {
                    let i = i as u8;
                    match chip.kind {
                        Kind::Plain => {}
                        Kind::Speculation => out.extend(
                            Color::ALL
                                .into_iter()
                                .filter(|c| self.markers[c.index()] < GONE)
                                .map(|color| Action::Speculate { chip: i, color }),
                        ),
                        Kind::Aggressive => out.push(Action::Aggressive { chip: i }),
                        Kind::Swap => {
                            for give in (0..hand.len() as u8).filter(|&g| g != i) {
                                for target in (0..self.players).map(Seat).filter(|&t| t != seat) {
                                    for color in Color::ALL {
                                        if self.holds(target, color) {
                                            out.push(Action::Swap {
                                                chip: i,
                                                give,
                                                target,
                                                color,
                                            });
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            Phase::Draws { .. } => {
                out.extend(self.open_piles().map(|color| Action::Draw { color }))
            }
            Phase::Surrender { color, .. } => out.extend(
                self.hands[seat.index()]
                    .iter()
                    .enumerate()
                    .filter(|(_, c)| c.color == color)
                    .map(|(i, _)| Action::Surrender { chip: i as u8 }),
            ),
            Phase::Over => {}
        }
        out
    }

    fn push_marker(&mut self, color: Color, steps: u8) {
        let m = &mut self.markers[color.index()];
        if *m >= GONE {
            return;
        }
        *m = (*m + steps).min(GONE);
        if *m == GONE {
            self.log.push(Event::Crash { color });
        }
    }

    fn draw(&mut self, seat: Seat, color: Color) {
        let kind = self.piles[color.index()].pop().expect("an open pile");
        self.hands[seat.index()].push(Chip {
            color,
            kind,
            seen: 1 << seat.0,
        });
        self.log.push(Event::Draw { seat, color });
        self.push_marker(color, 1);
    }

    /// The turn is over: the game ends with the supply, else the next seat plays.
    fn end_turn(&mut self) {
        if self.supply() == 0 {
            self.phase = Phase::Over;
        } else {
            self.turn = self.next(self.turn);
            self.phase = Phase::Turn;
        }
    }

    /// The victim's `chip` goes to the active player, the offered chip to the victim.
    fn complete_swap(&mut self, victim: Seat, chip: usize) {
        let active = self.turn;
        let mut taken = self.hands[victim.index()].remove(chip);
        taken.seen |= 1 << active.0;
        let (swap_chip, mut given) = self.offered.take().expect("a swap offers a chip");
        given.seen |= 1 << victim.0;
        self.log.push(Event::Swap {
            seat: active,
            chip: swap_chip,
            target: victim,
            gave: given.color,
            took: taken.color,
        });
        self.hands[active.index()].push(taken);
        self.hands[victim.index()].push(given);
        self.end_turn();
    }
}

/// [R] The value shown by the gray chip next to `spot`; nothing once gone.
pub fn spot_value(board: &[u8; 6], spot: u8) -> u32 {
    if spot >= GONE {
        0
    } else {
        u32::from(board[usize::from(spot / 2)])
    }
}

pub struct Nyse;

impl Game for Nyse {
    type State = State;
    type Action = Action;
    type View = View;
    type Config = Config;

    fn meta() -> GameMeta {
        GameMeta {
            id: "nyse",
            name: "NYSE",
            min_players: 2,
            max_players: 10,
            hidden_info: true,
            clock: true,
        }
    }

    fn new(config: &Config, players: u8, seed: u64) -> State {
        let mut rng = ChaCha8Rng::seed_from_u64(seed);
        let mut board = RULE_BOARD;
        if config.board == BoardOrder::Random {
            board.shuffle(&mut rng);
        }
        let mut removed = Vec::new();
        let piles = Color::ALL.map(|color| {
            let mut pile = chips_of_a_color();
            pile.shuffle(&mut rng);
            // [R] One chip of each colour, unseen, becomes its valuation marker.
            let kind = pile.pop().expect("11 chips");
            removed.push(Chip {
                color,
                kind,
                seen: 0,
            });
            pile
        });
        let turn = Seat((rng.gen::<u32>() % u32::from(players)) as u8);
        State {
            config: config.clone(),
            players,
            board,
            markers: [0; 4],
            piles,
            hands: vec![Vec::new(); usize::from(players)],
            removed,
            offered: None,
            turn,
            phase: Phase::Turn,
            log: Vec::new(),
        }
    }

    fn pending(s: &State) -> Pending {
        s.pending_seat()
            .map(Pending::one)
            .unwrap_or_else(Pending::none)
    }

    fn legal_actions(s: &State, seat: Seat) -> Vec<Action> {
        s.moves(seat)
    }

    fn apply(s: &mut State, seat: Seat, action: &Action) -> Result<(), Illegal> {
        if s.pending_seat() != Some(seat) {
            return Err(Illegal::new("Ce n'est pas ton tour."));
        }
        let hand_len = s.hands[seat.index()].len();
        let chip_at = |s: &State, i: u8| {
            s.hands[seat.index()]
                .get(usize::from(i))
                .copied()
                .ok_or_else(|| Illegal::new("Tu n'as pas ce jeton."))
        };
        match (s.phase, *action) {
            (Phase::Turn | Phase::Draws { .. }, Action::Draw { color }) => {
                if s.piles[color.index()].is_empty() {
                    return Err(Illegal::new("Cette pile est vide."));
                }
                s.draw(seat, color);
                match s.phase {
                    Phase::Draws { left } if left > 1 && s.supply() > 0 => {
                        s.phase = Phase::Draws { left: left - 1 };
                    }
                    _ => s.end_turn(),
                }
            }
            (Phase::Turn, Action::Discard { color }) => {
                let kind = s.piles[color.index()]
                    .pop()
                    .ok_or_else(|| Illegal::new("Cette pile est vide."))?;
                s.removed.push(Chip {
                    color,
                    kind,
                    seen: 0,
                });
                s.log.push(Event::Discard { seat, color });
                s.end_turn();
            }
            (Phase::Turn, Action::Speculate { chip, color }) => {
                let played = chip_at(s, chip)?;
                if played.kind != Kind::Speculation {
                    return Err(Illegal::new("Ce jeton n'a pas de bouts de flèches."));
                }
                if s.markers[color.index()] >= GONE {
                    return Err(Illegal::new("Ce marqueur a quitté la partie."));
                }
                s.hands[seat.index()].remove(usize::from(chip));
                s.log.push(Event::Speculate {
                    seat,
                    chip: played.color,
                    color,
                });
                s.push_marker(color, 2);
                s.end_turn();
            }
            (Phase::Turn, Action::Aggressive { chip }) => {
                let played = chip_at(s, chip)?;
                if played.kind != Kind::Aggressive {
                    return Err(Illegal::new("Ce jeton n'a pas de cercles."));
                }
                s.hands[seat.index()].remove(usize::from(chip));
                s.log.push(Event::Aggressive {
                    seat,
                    chip: played.color,
                });
                s.phase = Phase::Draws { left: 2 };
            }
            (
                Phase::Turn,
                Action::Swap {
                    chip,
                    give,
                    target,
                    color,
                },
            ) => {
                let played = chip_at(s, chip)?;
                chip_at(s, give)?;
                if played.kind != Kind::Swap {
                    return Err(Illegal::new("Ce jeton n'a pas de flèches d'échange."));
                }
                if give == chip || hand_len < 2 {
                    return Err(Illegal::new("Il faut donner un autre jeton."));
                }
                if target == seat || target.0 >= s.players {
                    return Err(Illegal::new("Choisis un autre joueur."));
                }
                if !s.holds(target, color) {
                    return Err(Illegal::new("Ce joueur n'a pas de jeton de cette couleur."));
                }
                let hand = &mut s.hands[seat.index()];
                let (hi, lo) = (chip.max(give), chip.min(give));
                let first = hand.remove(usize::from(hi));
                let second = hand.remove(usize::from(lo));
                let offered = if hi == give { first } else { second };
                s.offered = Some((played.color, offered));
                let choices: Vec<usize> = s.hands[target.index()]
                    .iter()
                    .enumerate()
                    .filter(|(_, c)| c.color == color)
                    .map(|(i, _)| i)
                    .collect();
                if choices.len() == 1 {
                    s.complete_swap(target, choices[0]);
                } else {
                    s.phase = Phase::Surrender {
                        victim: target,
                        color,
                    };
                }
            }
            (Phase::Surrender { victim, color }, Action::Surrender { chip }) => {
                let c = chip_at(s, chip)?;
                if c.color != color {
                    return Err(Illegal::new(
                        "Il faut donner un jeton de la couleur demandée.",
                    ));
                }
                s.complete_swap(victim, usize::from(chip));
            }
            _ => return Err(Illegal::new("Action impossible maintenant.")),
        }
        Ok(())
    }

    fn view(s: &State, viewer: Viewer) -> View {
        View::of(s, viewer)
    }

    fn outcome(s: &State) -> Option<Outcome> {
        s.is_over().then(|| Outcome::Ranked(s.ranks()))
    }

    /// The first legal move: a draw, or the first chip asked for.
    fn timeout_action(s: &State, seat: Seat) -> Option<Action> {
        s.moves(seat).into_iter().next()
    }

    fn options() -> Vec<GameOption> {
        vec![GameOption {
            key: "board",
            kind: OptionKind::Choice {
                values: &["Standard", "Random"],
                default: "Standard",
            },
        }]
    }
}
