//! Silver Screen (Reiner Knizia, Cambridge Games Factory, 2012, never
//! released): auction production cards, make movies, attend parties, win
//! awards. Rules and their sources: RULES.md.

pub mod cards;
mod heuristics;
pub mod testing;
mod view;

pub use cards::{Color, Icon, Kind, Production, Title, PRODUCTION, TITLES};
pub use view::{MovieView, PhaseView, SeatView, View};

use ludo_core::{Determinize, Game, GameMeta, Illegal, Outcome, Pending, Seat, Viewer};
use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha8Rng;
use serde::{Deserialize, Serialize};

pub struct SilverScreen;

/// [R] Seasons in a game, one deck each.
pub const SEASONS: usize = 4;
/// [R] Cards in a season deck.
pub const DECK: usize = 17;
/// [R] Cards in an auction.
pub const LOT: usize = 3;
/// [R] Money each player starts with (six 1s and three 2s).
pub const START_MONEY: u32 = 12;
/// [R] Yellow bonus chips in the box (❓ none left, no chip).
pub const CHIPS: u8 = 16;
/// [R] Points of a yellow chip.
pub const CHIP_POINTS: u32 = 2;
/// Events kept for the table to read.
pub const RECENT: usize = 8;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Award {
    /// [R] Best movie after season 1, 2 or 3 (0-based season): 5 points.
    BestInSeason(u8),
    /// [R] Most yellow chips: 5 points.
    MostHistorical,
    BestHorror,
    BestDrama,
    BestComedy,
    WorstMovie,
    BestDirectors,
}

impl Award {
    pub fn points(self) -> u32 {
        match self {
            Award::BestInSeason(_) | Award::MostHistorical => 5,
            _ => 10,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Action {
    /// [R] Open the bidding (0 allowed) or raise it to this amount.
    Bid(u32),
    /// [R] Drop out of the auction.
    Pass,
    /// [R] Make a movie of these production cards (ids, sorted), taking
    /// this title (index in `TITLES`).
    Make { cards: Vec<u8>, title: u8 },
    /// [R] Make no movie now.
    Skip,
    /// [R] At the party: take this production card.
    Pick(u8),
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Movie {
    pub cards: Vec<u8>,
    pub title: u8,
    pub chip: bool,
}

impl Movie {
    pub fn key(&self) -> u8 {
        TITLES[usize::from(self.title)].key()
    }

    pub fn color(&self) -> Color {
        self.cards
            .iter()
            .map(|&c| PRODUCTION[usize::from(c)].color)
            .find(|&c| c != Color::Gray)
            .unwrap_or(Color::Gray)
    }

    fn count(&self, kinds: &[Kind]) -> usize {
        self.cards
            .iter()
            .filter(|&&c| kinds.contains(&PRODUCTION[usize::from(c)].kind))
            .count()
    }

    fn director(&self) -> u32 {
        self.cards
            .iter()
            .map(|&c| PRODUCTION[usize::from(c)])
            .filter(|p| p.kind == Kind::Director)
            .map(|p| u32::from(p.value))
            .sum()
    }
}

/// What happens after a movie decision.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Phase {
    /// [R] Bidding on `lot`: `bid` by `leader`; `in_` marks the seats still
    /// bidding; `to_act` decides. `opened` is false until the camera holder
    /// has placed the opening bid.
    Auction {
        lot: Vec<u8>,
        bid: u32,
        leader: u8,
        in_: Vec<bool>,
        to_act: u8,
        opened: bool,
    },
    /// [R] `seat` may make one movie; then the auctions go on, or the
    /// party goes on at `party` (index in `order`).
    Movie {
        seat: u8,
        party: Option<(Vec<u8>, usize)>,
    },
    /// [R] `order[at]` picks a party card.
    Party {
        order: Vec<u8>,
        at: usize,
    },
    Over,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Event {
    Won {
        seat: u8,
        bid: u32,
        lot: Vec<u8>,
        /// What each other seat received, and what stays in the middle.
        shares: Vec<u32>,
        pot: u32,
    },
    Made {
        seat: u8,
        movie: Movie,
    },
    Picked {
        seat: u8,
        card: u8,
    },
    Awarded {
        seat: u8,
        award: Award,
    },
    SeasonOver {
        season: u8,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct State {
    pub players: u8,
    /// Season being played (0-based); `SEASONS` once over.
    pub season: u8,
    /// Season decks, top last.
    pub decks: Vec<Vec<u8>>,
    /// Face-up party cards of each season.
    pub parties: Vec<Vec<u8>>,
    pub money: Vec<u32>,
    /// Money left in the middle after an uneven split.
    pub pot: u32,
    pub hands: Vec<Vec<u8>>,
    pub movies: Vec<Vec<Movie>>,
    pub titles_taken: Vec<bool>,
    pub awards: Vec<Vec<Award>>,
    pub chips_left: u8,
    pub camera: u8,
    pub phase: Phase,
    pub recent: Vec<Event>,
    /// Seed of the deal: never in a view.
    pub seed: u64,
}

/// [R] Checks the rules of a movie; its color and the sum of its values.
pub fn check_movie(cards: &[u8]) -> Result<(Color, u32), Illegal> {
    if cards.len() < 3 {
        return Err(Illegal::new(
            "Un film demande au moins 3 cartes de production.",
        ));
    }
    let mut sorted = cards.to_vec();
    sorted.sort_unstable();
    sorted.dedup();
    if sorted.len() != cards.len() || cards.iter().any(|&c| usize::from(c) >= PRODUCTION.len()) {
        return Err(Illegal::new("Carte inconnue ou en double."));
    }
    let count = |k: Kind| {
        cards
            .iter()
            .filter(|&&c| PRODUCTION[usize::from(c)].kind == k)
            .count()
    };
    if count(Kind::Director) != 1 {
        return Err(Illegal::new("Un film a exactement un réalisateur."));
    }
    if count(Kind::Star) > 2 {
        return Err(Illegal::new("Un film a au plus deux vedettes."));
    }
    for k in [Kind::Support, Kind::Effects, Kind::Music, Kind::Camera] {
        if count(k) > 1 {
            return Err(Illegal::new(
                "Un film a au plus un second rôle, un effet spécial, une musique et une caméra.",
            ));
        }
    }
    let mut colors: Vec<Color> = cards
        .iter()
        .map(|&c| PRODUCTION[usize::from(c)].color)
        .filter(|&c| c != Color::Gray)
        .collect();
    colors.dedup();
    colors.sort();
    colors.dedup();
    let color = match colors.as_slice() {
        [c] => *c,
        [] => return Err(Illegal::new("Un film a au moins une carte de couleur.")),
        _ => {
            return Err(Illegal::new(
                "Les cartes de couleur d'un film sont de la même couleur.",
            ))
        }
    };
    let sum = cards
        .iter()
        .map(|&c| u32::from(PRODUCTION[usize::from(c)].value))
        .sum();
    Ok((color, sum))
}

/// [R] The titles a movie worth `sum` may take: every free title of that
/// exact value; else the best free title of the next lower value.
pub fn titles_for(sum: u32, taken: &[bool]) -> Vec<u8> {
    let free = |i: usize| !taken[i] && u32::from(TITLES[i].value) <= sum;
    let Some(best) = (0..TITLES.len())
        .filter(|&i| free(i))
        .max_by_key(|&i| TITLES[i].key())
    else {
        return Vec::new();
    };
    let value = TITLES[best].value;
    if u32::from(value) == sum {
        (0..TITLES.len())
            .filter(|&i| free(i) && TITLES[i].value == value)
            .map(|i| i as u8)
            .collect()
    } else {
        vec![best as u8]
    }
}

/// [R] The movie earns a yellow chip if its cards match every icon of its
/// title. ❓ A top hat takes a star or a supporting actor not used for a
/// star icon.
pub fn earns_chip(cards: &[u8], title: u8) -> bool {
    let has = |k: Kind| {
        cards
            .iter()
            .filter(|&&c| PRODUCTION[usize::from(c)].kind == k)
            .count()
    };
    let icons = TITLES[usize::from(title)].icons;
    let need = |i: Icon| icons.iter().filter(|&&x| x == i).count();
    let stars = need(Icon::Star);
    has(Kind::Star) >= stars
        && has(Kind::Star) + has(Kind::Support) >= stars + need(Icon::Actor)
        && has(Kind::Effects) >= need(Icon::Effects)
        && has(Kind::Music) >= need(Icon::Music)
        && has(Kind::Camera) >= need(Icon::Camera)
}

/// What sets two production cards apart in a movie.
fn signature(card: u8) -> (Kind, Color, u8) {
    let p = PRODUCTION[usize::from(card)];
    (p.kind, p.color, p.value)
}

/// [R] Every movie `hand` can make, one per set of distinct cards (equal
/// cards — same kind, color and value — give the same movie): sorted card
/// ids and the sum.
pub fn movies_in(hand: &[u8]) -> Vec<(Vec<u8>, u32)> {
    // One representative per signature, with how many copies.
    let mut reps: Vec<(u8, usize)> = Vec::new();
    let mut sorted = hand.to_vec();
    sorted.sort_unstable();
    for &c in &sorted {
        match reps.iter_mut().find(|(r, _)| signature(*r) == signature(c)) {
            Some((_, n)) => *n += 1,
            None => reps.push((c, 1)),
        }
    }
    let of = |k: Kind, color: Option<Color>| -> Vec<u8> {
        reps.iter()
            .filter(|(c, _)| {
                let p = PRODUCTION[usize::from(*c)];
                p.kind == k && color.is_none_or(|col| p.color == col)
            })
            .map(|(c, _)| *c)
            .collect()
    };
    // Second copy of a star signature, for two equal stars.
    let twin = |c: u8| -> Option<u8> {
        sorted
            .iter()
            .copied()
            .find(|&x| x != c && signature(x) == signature(c))
    };
    let directors = of(Kind::Director, None);
    let stars = of(Kind::Star, None);
    let mut star_sets: Vec<Vec<u8>> = vec![Vec::new()];
    for (i, &a) in stars.iter().enumerate() {
        star_sets.push(vec![a]);
        for &b in &stars[i + 1..] {
            star_sets.push(vec![a, b]);
        }
        if let Some(b) = twin(a) {
            star_sets.push(vec![a, b]);
        }
    }
    let mut out = Vec::new();
    for color in [Color::Red, Color::Blue, Color::Green] {
        let opt = |k: Kind| -> Vec<Option<u8>> {
            std::iter::once(None)
                .chain(of(k, Some(color)).into_iter().map(Some))
                .collect()
        };
        let (sup, eff, mus, cam) = (
            opt(Kind::Support),
            opt(Kind::Effects),
            opt(Kind::Music),
            opt(Kind::Camera),
        );
        for &d in &directors {
            for s in &sup {
                for e in &eff {
                    for m in &mus {
                        for c in &cam {
                            let colored: Vec<u8> = [*s, *e, *m, *c].into_iter().flatten().collect();
                            if colored.is_empty() {
                                continue;
                            }
                            for st in &star_sets {
                                let mut cards = vec![d];
                                cards.extend(&colored);
                                cards.extend(st);
                                if cards.len() < 3 {
                                    continue;
                                }
                                cards.sort_unstable();
                                let sum = cards
                                    .iter()
                                    .map(|&x| u32::from(PRODUCTION[usize::from(x)].value))
                                    .sum();
                                out.push((cards, sum));
                            }
                        }
                    }
                }
            }
        }
    }
    out
}

/// [R] A seat's score: titles, money, awards, chips.
pub fn score(s: &State, seat: usize) -> u32 {
    let titles: u32 = s.movies[seat]
        .iter()
        .map(|m| u32::from(TITLES[usize::from(m.title)].value))
        .sum();
    let chips = s.movies[seat].iter().filter(|m| m.chip).count() as u32;
    titles
        + s.money[seat]
        + s.awards[seat].iter().map(|a| a.points()).sum::<u32>()
        + CHIP_POINTS * chips
}

/// The key of a seat's best movie (0 without any).
pub fn best_movie(s: &State, seat: usize) -> u8 {
    s.movies[seat]
        .iter()
        .map(|m| m.key() + 1)
        .max()
        .unwrap_or(0)
}

fn shuffle<R: Rng + ?Sized>(cards: &mut [u8], rng: &mut R) {
    for i in (1..cards.len()).rev() {
        let j = (rng.gen::<u32>() % (i as u32 + 1)) as usize;
        cards.swap(i, j);
    }
}

impl State {
    pub fn over(&self) -> bool {
        matches!(self.phase, Phase::Over)
    }

    fn note(&mut self, e: Event) {
        self.recent.push(e);
        if self.recent.len() > RECENT {
            self.recent.remove(0);
        }
    }

    fn next(&self, seat: u8) -> u8 {
        (seat + 1) % self.players
    }

    /// The seat that must decide now.
    pub fn to_act(&self) -> Option<u8> {
        match &self.phase {
            Phase::Auction { to_act, .. } => Some(*to_act),
            Phase::Movie { seat, .. } => Some(*seat),
            Phase::Party { order, at } => Some(order[*at]),
            Phase::Over => None,
        }
    }

    /// [R] The camera holder turns up the next lot, or the party starts.
    fn next_auction(&mut self) {
        let season = usize::from(self.season);
        let deck = &mut self.decks[season];
        if deck.is_empty() {
            self.start_party();
            return;
        }
        let n = deck.len().min(LOT);
        let lot: Vec<u8> = deck.split_off(deck.len() - n).into_iter().rev().collect();
        let in_ = vec![true; usize::from(self.players)];
        self.phase = Phase::Auction {
            lot,
            bid: 0,
            leader: self.camera,
            in_,
            to_act: self.camera,
            opened: false,
        };
    }

    /// [R] Party order: most stars and supporting actors in one's movies,
    /// then the best movie; the camera holder wins every tie. ❓ Remaining
    /// ties go clockwise from the camera holder.
    fn start_party(&mut self) {
        let n = self.players;
        let mut order: Vec<u8> = (0..n).map(|k| (self.camera + k) % n).collect();
        let key = |s: &State, seat: u8| {
            let i = usize::from(seat);
            let actors: usize = s.movies[i]
                .iter()
                .map(|m| m.count(&[Kind::Star, Kind::Support]))
                .sum();
            (actors, best_movie(s, i))
        };
        let camera = self.camera;
        // Stable sort: equal keys keep clockwise order, camera first.
        order.sort_by(|&a, &b| {
            key(self, b)
                .cmp(&key(self, a))
                .then_with(|| (b == camera).cmp(&(a == camera)))
        });
        // Only as many pickers as cards (always all players by setup).
        let cards = self.parties[usize::from(self.season)].len();
        order.truncate(cards);
        if order.is_empty() {
            self.end_season();
        } else {
            self.phase = Phase::Party { order, at: 0 };
        }
    }

    /// [R] Awards of the season, then the next season or the end.
    fn end_season(&mut self) {
        let season = self.season;
        let n = usize::from(self.players);
        let best = |s: &State, filter: &dyn Fn(&Movie) -> bool, lowest: bool| -> Option<u8> {
            let mut found: Option<(u8, u8)> = None;
            for (seat, movies) in s.movies.iter().enumerate().take(n) {
                for m in movies.iter().filter(|m| filter(m)) {
                    let k = m.key();
                    let better = match found {
                        None => true,
                        Some((fk, _)) => (lowest && k < fk) || (!lowest && k > fk),
                    };
                    if better {
                        found = Some((k, seat as u8));
                    }
                }
            }
            found.map(|(_, seat)| seat)
        };
        let mut given: Vec<(u8, Award)> = Vec::new();
        if usize::from(season) + 1 < SEASONS {
            if let Some(seat) = best(self, &|_| true, false) {
                given.push((seat, Award::BestInSeason(season)));
            }
        } else {
            for (color, award) in [
                (Color::Red, Award::BestHorror),
                (Color::Blue, Award::BestDrama),
                (Color::Green, Award::BestComedy),
            ] {
                if let Some(seat) = best(self, &|m| m.color() == color, false) {
                    given.push((seat, award));
                }
            }
            if let Some(seat) = best(self, &|_| true, true) {
                given.push((seat, Award::WorstMovie));
            }
            // [R] Directors: total of directors, then the best movie.
            let directors = (0..n)
                .filter(|&i| !self.movies[i].is_empty())
                .max_by_key(|&i| {
                    (
                        self.movies[i].iter().map(Movie::director).sum::<u32>(),
                        best_movie(self, i),
                    )
                });
            if let Some(seat) = directors {
                given.push((seat as u8, Award::BestDirectors));
            }
            // [R] Most chips; ties: first clockwise from the camera holder
            // (❓ the holder included). ❓ Not given without any chip.
            let chips = |i: usize| self.movies[i].iter().filter(|m| m.chip).count();
            let top = (0..n).map(chips).max().unwrap_or(0);
            if top > 0 {
                let seat = (0..self.players)
                    .map(|k| (self.camera + k) % self.players)
                    .find(|&x| chips(usize::from(x)) == top)
                    .expect("top exists");
                given.push((seat, Award::MostHistorical));
            }
        }
        for (seat, award) in given {
            self.awards[usize::from(seat)].push(award);
            self.note(Event::Awarded { seat, award });
        }
        self.note(Event::SeasonOver { season });
        self.season += 1;
        if usize::from(self.season) >= SEASONS {
            self.phase = Phase::Over;
        } else {
            self.next_auction();
        }
    }

    /// After a movie decision: next auction, or the party goes on.
    fn after_movie(&mut self, party: Option<(Vec<u8>, usize)>) {
        match party {
            None => self.next_auction(),
            Some((order, at)) if at + 1 < order.len() => {
                self.phase = Phase::Party { order, at: at + 1 };
            }
            Some(_) => self.end_season(),
        }
    }
}

impl SilverScreen {
    /// [R] The last bidder wins: the bid goes to the middle and is split
    /// evenly among the others; the remainder stays for the next split.
    fn resolve_auction(s: &mut State, winner: u8, bid: u32, lot: Vec<u8>) {
        let w = usize::from(winner);
        let others = u32::from(s.players) - 1;
        s.money[w] -= bid;
        s.pot += bid;
        let share = s.pot / others;
        s.pot %= others;
        let mut shares = vec![0; usize::from(s.players)];
        for (i, m) in s.money.iter_mut().enumerate() {
            if i != w {
                *m += share;
                shares[i] = share;
            }
        }
        s.hands[w].extend(&lot);
        s.camera = winner;
        s.note(Event::Won {
            seat: winner,
            bid,
            lot,
            shares,
            pot: s.pot,
        });
        s.phase = Phase::Movie {
            seat: winner,
            party: None,
        };
    }
}

impl Game for SilverScreen {
    type State = State;
    type Action = Action;
    type View = View;
    type Config = Config;

    fn meta() -> GameMeta {
        GameMeta {
            id: "silver-screen",
            name: "Silver Screen",
            min_players: 2,
            max_players: 4,
            hidden_info: true,
            clock: true,
        }
    }

    fn new(_config: &Config, players: u8, seed: u64) -> State {
        let n = usize::from(players);
        let mut cards: Vec<u8> = (0..PRODUCTION.len() as u8).collect();
        let mut rng = ChaCha8Rng::seed_from_u64(seed);
        shuffle(&mut cards, &mut rng);
        let mut decks: Vec<Vec<u8>> = cards.chunks(DECK).map(<[u8]>::to_vec).collect();
        // [R] The party cards come from the top of each deck.
        let parties = decks.iter_mut().map(|d| d.split_off(d.len() - n)).collect();
        let mut s = State {
            players,
            season: 0,
            decks,
            parties,
            money: vec![START_MONEY; n],
            pot: 0,
            hands: vec![Vec::new(); n],
            movies: vec![Vec::new(); n],
            titles_taken: vec![false; TITLES.len()],
            awards: vec![Vec::new(); n],
            chips_left: CHIPS,
            // ❓ The rules give the camera to whoever saw a movie last.
            camera: 0,
            phase: Phase::Over,
            recent: Vec::new(),
            seed,
        };
        s.next_auction();
        s
    }

    fn pending(s: &State) -> Pending {
        match s.to_act() {
            Some(seat) => Pending::one(Seat(seat)),
            None => Pending::none(),
        }
    }

    fn legal_actions(s: &State, seat: Seat) -> Vec<Action> {
        if s.to_act() != Some(seat.0) {
            return Vec::new();
        }
        let i = seat.index();
        match &s.phase {
            Phase::Auction { bid, opened, .. } => {
                if *opened {
                    std::iter::once(Action::Pass)
                        .chain((bid + 1..=s.money[i]).map(Action::Bid))
                        .collect()
                } else {
                    (0..=s.money[i]).map(Action::Bid).collect()
                }
            }
            Phase::Movie { .. } => {
                let mut out = vec![Action::Skip];
                for (cards, sum) in movies_in(&s.hands[i]) {
                    for title in titles_for(sum, &s.titles_taken) {
                        out.push(Action::Make {
                            cards: cards.clone(),
                            title,
                        });
                    }
                }
                out
            }
            Phase::Party { .. } => s.parties[usize::from(s.season)]
                .iter()
                .map(|&c| Action::Pick(c))
                .collect(),
            Phase::Over => Vec::new(),
        }
    }

    fn apply(s: &mut State, seat: Seat, action: &Action) -> Result<(), Illegal> {
        if s.over() {
            return Err(Illegal::new("La partie est terminée."));
        }
        if s.to_act() != Some(seat.0) {
            return Err(Illegal::new("Ce n'est pas ton tour."));
        }
        let i = seat.index();
        let phase = s.phase.clone();
        match (phase, action) {
            (
                Phase::Auction {
                    lot,
                    bid,
                    leader,
                    mut in_,
                    opened,
                    ..
                },
                Action::Bid(_) | Action::Pass,
            ) => {
                let (bid, leader) = match action {
                    Action::Bid(x) => {
                        if *x > s.money[i] {
                            return Err(Illegal::new("Tu n'as pas assez d'argent."));
                        }
                        if opened && *x <= bid {
                            return Err(Illegal::new("Il faut surenchérir."));
                        }
                        (*x, seat.0)
                    }
                    _ => {
                        if !opened {
                            return Err(Illegal::new(
                                "Celui qui a la caméra ouvre les enchères (0 permis).",
                            ));
                        }
                        in_[i] = false;
                        (bid, leader)
                    }
                };
                if in_.iter().filter(|&&x| x).count() == 1 {
                    SilverScreen::resolve_auction(s, leader, bid, lot);
                    return Ok(());
                }
                let mut next = s.next(seat.0);
                while !in_[usize::from(next)] {
                    next = s.next(next);
                }
                s.phase = Phase::Auction {
                    lot,
                    bid,
                    leader,
                    in_,
                    to_act: next,
                    opened: true,
                };
            }
            (Phase::Movie { party, .. }, Action::Skip) => s.after_movie(party),
            (Phase::Movie { party, .. }, Action::Make { cards, title }) => {
                if cards.iter().any(|c| !s.hands[i].contains(c)) {
                    return Err(Illegal::new("Ces cartes ne sont pas dans ta main."));
                }
                let (_, sum) = check_movie(cards)?;
                if !titles_for(sum, &s.titles_taken).contains(title) {
                    return Err(Illegal::new(
                        if titles_for(sum, &s.titles_taken).is_empty() {
                            "Aucun titre libre pour cette valeur : reprends tes cartes."
                        } else {
                            "Ce n'est pas le titre que ce film doit prendre."
                        },
                    ));
                }
                let mut cards = cards.clone();
                cards.sort_unstable();
                s.hands[i].retain(|c| !cards.contains(c));
                s.titles_taken[usize::from(*title)] = true;
                let chip = s.chips_left > 0 && earns_chip(&cards, *title);
                if chip {
                    s.chips_left -= 1;
                }
                let movie = Movie {
                    cards,
                    title: *title,
                    chip,
                };
                s.movies[i].push(movie.clone());
                s.note(Event::Made {
                    seat: seat.0,
                    movie,
                });
                s.after_movie(party);
            }
            (Phase::Party { order, at }, Action::Pick(card)) => {
                let season = usize::from(s.season);
                let Some(k) = s.parties[season].iter().position(|c| c == card) else {
                    return Err(Illegal::new("Cette carte n'est pas à la fête."));
                };
                s.parties[season].remove(k);
                s.hands[i].push(*card);
                s.note(Event::Picked {
                    seat: seat.0,
                    card: *card,
                });
                s.phase = Phase::Movie {
                    seat: seat.0,
                    party: Some((order, at)),
                };
            }
            (Phase::Auction { .. }, _) => {
                return Err(Illegal::new("Enchéris ou passe."));
            }
            (Phase::Movie { .. }, _) => {
                return Err(Illegal::new("Fais un film ou passe."));
            }
            (Phase::Party { .. }, _) => {
                return Err(Illegal::new("Prends une carte de la fête."));
            }
            (Phase::Over, _) => unreachable!(),
        }
        Ok(())
    }

    fn view(s: &State, viewer: Viewer) -> View {
        View::of(s, viewer)
    }

    /// [R] Most points; ties: the best movie; else a tie.
    fn outcome(s: &State) -> Option<Outcome> {
        s.over().then(|| {
            let keys: Vec<(u32, u8)> = (0..usize::from(s.players))
                .map(|i| (score(s, i), best_movie(s, i)))
                .collect();
            Outcome::Ranked(
                keys.iter()
                    .map(|mine| keys.iter().filter(|o| *o > mine).count() as u8)
                    .collect(),
            )
        })
    }

    /// Open at 0, pass, make no movie, take the first party card.
    fn timeout_action(s: &State, seat: Seat) -> Option<Action> {
        if s.to_act() != Some(seat.0) {
            return None;
        }
        Some(match &s.phase {
            Phase::Auction { opened: false, .. } => Action::Bid(0),
            Phase::Auction { .. } => Action::Pass,
            Phase::Movie { .. } => Action::Skip,
            Phase::Party { .. } => Action::Pick(s.parties[usize::from(s.season)][0]),
            Phase::Over => return None,
        })
    }
}

impl Determinize for SilverScreen {
    /// Hidden: the order and content of the season decks (the money of the
    /// others is secret but follows from public bids, so it is kept).
    fn determinize<R: Rng + ?Sized>(s: &State, _observer: Seat, rng: &mut R) -> State {
        let mut d = s.clone();
        d.seed = rng.gen();
        let mut pool: Vec<u8> = d.decks.iter().flatten().copied().collect();
        shuffle(&mut pool, rng);
        for deck in d.decks.iter_mut() {
            let len = deck.len();
            *deck = pool.drain(..len).collect();
        }
        d
    }
}
