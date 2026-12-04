//! The cards of the game [P]: 68 production cards, 24 movie titles.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Kind {
    Director,
    Star,
    Support,
    Effects,
    Music,
    Camera,
}

/// Gray cards (directors, stars) fit any movie; the others give its genre.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Color {
    Gray,
    /// Horror.
    Red,
    /// Drama.
    Blue,
    /// Comedy.
    Green,
}

/// An icon of a movie title.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Icon {
    Star,
    /// ❓ The top hat (supporting actor): a star or a supporting actor.
    Actor,
    Effects,
    Music,
    Camera,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct Production {
    pub name: &'static str,
    pub kind: Kind,
    pub color: Color,
    pub value: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct Title {
    pub name: &'static str,
    pub value: u8,
    /// Beats the other title of the same value.
    pub plus: bool,
    pub icons: &'static [Icon],
}

impl Title {
    /// Order of titles: value, then the + one.
    pub fn key(&self) -> u8 {
        self.value * 2 + u8::from(self.plus)
    }
}

const fn p(name: &'static str, kind: Kind, color: Color, value: u8) -> Production {
    Production {
        name,
        kind,
        color,
        value,
    }
}

use Color::{Blue, Gray, Green, Red};
use Kind::{Camera, Director, Effects, Music, Star, Support};

pub static PRODUCTION: [Production; 68] = [
    p("Buster Keaton", Director, Gray, 4),
    p("Raoul Walsh", Director, Gray, 4),
    p("Charlie Chaplin", Director, Gray, 3),
    p("Fritz Lang", Director, Gray, 3),
    p("F.W. Murnau", Director, Gray, 3),
    p("Alfred Hitchcock", Director, Gray, 3),
    p("Clyde Bruckman", Director, Gray, 2),
    p("Wallace Worsley", Director, Gray, 2),
    p("Harry A. Pollard", Director, Gray, 2),
    p("J. Charles Hydon", Director, Gray, 2),
    p("King Vidor", Director, Gray, 2),
    p("Fred Niblo", Director, Gray, 2),
    p("Frank Lloyd", Director, Gray, 1),
    p("Robert J. Flaherty", Director, Gray, 1),
    p("Paul Wegener", Director, Gray, 1),
    p("John G. Blystone", Director, Gray, 1),
    p("Reiner Knizia", Star, Gray, 0),
    p("Paul Wegener", Star, Gray, 1),
    p("Douglas Fairbanks", Star, Gray, 1),
    p("Aleksandr Antonov", Star, Gray, 2),
    p("Charlie Chaplin", Star, Gray, 2),
    p("Lon Chaney", Star, Gray, 3),
    p("Buster Keaton", Star, Gray, 3),
    p("Max Schreck", Support, Red, 1),
    p("Anny Ondra", Support, Red, 1),
    p("Patsy Ruth Miller", Support, Red, 2),
    p("Mary Philbin", Support, Red, 2),
    p("John Barrymore", Support, Red, 3),
    p("Albert Steinrück", Support, Red, 3),
    p("Allakariallak", Support, Blue, 1),
    p("Tom Mix", Support, Blue, 1),
    p("Al Jolson", Support, Blue, 2),
    p("Brigitte Helm", Support, Blue, 2),
    p("Vladimir Barsky", Support, Blue, 3),
    p("Julanne Johnston", Support, Blue, 3),
    p("Marion Mack", Support, Green, 1),
    p("Hobart Bosworth", Support, Green, 1),
    p("Renée Adorée", Support, Green, 2),
    p("Joe Keaton", Support, Green, 2),
    p("John Gilbert", Support, Green, 3),
    p("Natalie Talmadge", Support, Green, 3),
    p("Hans Erdmann", Music, Red, 3),
    p("Betty Olivero", Music, Red, 2),
    p("Giuseppe Becce", Music, Red, 1),
    p("Louis Silvers", Music, Blue, 3),
    p("Mortimer Wilson", Music, Blue, 2),
    p("William Axt", Music, Blue, 1),
    p("Carli Elinor", Music, Green, 3),
    p("William Axt", Music, Green, 2),
    p("Max Terr", Music, Green, 1),
    p("Albin Grau", Effects, Red, 3),
    p("Carl Boese", Effects, Red, 2),
    p("Walter Reimann", Effects, Red, 1),
    p("Eduard Tissé", Effects, Blue, 3),
    p("Günther Rittau", Effects, Blue, 2),
    p("Robert L. Surtees", Effects, Blue, 1),
    p("John G. Blystone", Effects, Green, 3),
    p("Irving Thalberg", Effects, Green, 2),
    p("Roland Totheroh", Effects, Green, 1),
    p("Fritz Arno Wagner", Camera, Red, 3),
    p("Bilgi Ebiri", Camera, Red, 2),
    p("Willy Hameister", Camera, Red, 1),
    p("Arthur Edeson", Camera, Blue, 3),
    p("Hal Mohr", Camera, Blue, 2),
    p("Eduard Tissé", Camera, Blue, 1),
    p("Roland Totheroh", Camera, Green, 3),
    p("Gordon Jennings", Camera, Green, 2),
    p("Elgin Lessley", Camera, Green, 1),
];

const fn t(name: &'static str, value: u8, plus: bool, icons: &'static [Icon]) -> Title {
    Title {
        name,
        value,
        plus,
        icons,
    }
}

use Icon as I;

/// In increasing order.
pub static TITLES: [Title; 24] = [
    t("Nanook of the North", 1, false, &[I::Star]),
    t("The Great K&A Train Robbery", 2, false, &[I::Actor]),
    t("Uncle Tom's Cabin", 3, false, &[I::Star, I::Actor]),
    t("Blackmail", 4, false, &[I::Star, I::Camera]),
    t("The Unknown", 4, true, &[I::Camera]),
    t("Nosferatu", 5, false, &[I::Star, I::Effects]),
    t("The Cabinet of Dr. Caligari", 5, true, &[I::Effects]),
    t("The Big Parade", 6, false, &[I::Star, I::Music]),
    t("Dr. Jekyll & Mr. Hyde", 6, true, &[I::Music]),
    t(
        "The Phantom of the Opera",
        7,
        false,
        &[I::Music, I::Effects],
    ),
    t(
        "The Hunchback of Notre Dame",
        7,
        true,
        &[I::Actor, I::Camera],
    ),
    t("Safety Last!", 8, false, &[I::Music, I::Camera]),
    t("The Golem", 8, true, &[I::Actor, I::Effects]),
    t("Sunrise", 9, false, &[I::Effects, I::Camera]),
    t("The Jazz Singer", 9, true, &[I::Actor, I::Music]),
    t("The Gold Rush", 10, false, &[I::Actor, I::Actor]),
    t("Wings", 11, false, &[I::Star, I::Effects, I::Camera]),
    t(
        "The Passion of Joan of Arc",
        12,
        false,
        &[I::Star, I::Music, I::Camera],
    ),
    t("Ben Hur", 13, false, &[I::Star, I::Music, I::Effects]),
    t("Faust", 14, false, &[I::Music, I::Effects, I::Camera]),
    t(
        "Metropolis",
        15,
        false,
        &[I::Star, I::Music, I::Effects, I::Camera],
    ),
    t(
        "Battleship Potemkin",
        16,
        false,
        &[I::Star, I::Actor, I::Music, I::Effects, I::Camera],
    ),
    t(
        "Our Hospitality",
        17,
        false,
        &[I::Star, I::Actor, I::Actor, I::Music, I::Effects, I::Camera],
    ),
    // ❓ No icon can be read on this card.
    t("The Thief of Bagdad", 18, false, &[]),
];
