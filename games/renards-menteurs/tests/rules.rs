//! RULES.md, point by point.

use ludo_core::{Game, Outcome, Seat, Viewer};
use renards_menteurs::puzzle::neighbours;
use renards_menteurs::{Action, Config, Level, Mark, Puzzle, RenardsMenteurs, Size, State, Status};

/// The grid of [C].
const CAPTURE: [u8; 36] = [
    0, 3, 3, 1, 2, 0, //
    3, 4, 2, 3, 1, 1, //
    0, 2, 1, 0, 1, 1, //
    3, 2, 1, 1, 1, 2, //
    2, 0, 2, 4, 1, 1, //
    2, 3, 1, 0, 1, 0,
];

/// The second grid of [C], 17 foxes, the owl of its last row given.
const CAPTURE_2: [u8; 36] = [
    0, 1, 1, 1, 0, 1, //
    1, 4, 4, 3, 1, 2, //
    1, 1, 2, 4, 4, 0, //
    1, 3, 4, 2, 2, 0, //
    3, 1, 2, 0, 2, 2, //
    1, 3, 1, 1, 3, 2,
];

const CAPTURE_FOXES: [&str; 6] = ["FF.F..", ".FF.F.", "F.....", "F....F", "FFFF..", "F.FF.."];

fn mask(rows: &[&str]) -> u64 {
    rows.concat()
        .bytes()
        .enumerate()
        .filter(|(_, b)| *b == b'F')
        .fold(0, |m, (i, _)| m | 1 << i)
}

fn capture() -> State {
    State::fresh(
        Config::default(),
        Puzzle {
            side: 6,
            clues: CAPTURE.to_vec(),
            foxes: 16,
            solution: mask(&CAPTURE_FOXES),
            given: 0,
        },
    )
}

fn mark(s: &mut State, cell: usize, mark: Mark) {
    let cell = cell as u8;
    RenardsMenteurs::apply(s, Seat(0), &Action::Mark { cell, mark }).expect("a legal mark");
}

/// Every placement of `foxes` foxes that fits the clues, by plain search:
/// it shares nothing with the solver's deductions.
fn all_solutions(side: usize, clues: &[u8], foxes: u32) -> Vec<u64> {
    fn says_right(side: usize, clues: &[u8], set: u64, cell: usize) -> bool {
        let truth = (neighbours(side, cell) & set).count_ones() == u32::from(clues[cell]);
        truth == (set >> cell & 1 == 0)
    }
    fn go(side: usize, clues: &[u8], foxes: u32, cell: usize, set: u64, out: &mut Vec<u64>) {
        let n = clues.len();
        let placed = set.count_ones();
        if placed > foxes || placed + (n - cell) as u32 <= foxes.saturating_sub(1) {
            return;
        }
        if cell == n {
            if (n - side..n).all(|c| says_right(side, clues, set, c)) {
                out.push(set);
            }
            return;
        }
        for next in [set, set | 1 << cell] {
            // The burrow above has all its neighbours now.
            if cell < side || says_right(side, clues, next, cell - side) {
                go(side, clues, foxes, cell + 1, next, out);
            }
        }
    }
    let mut out = Vec::new();
    go(side, clues, foxes, 0, 0, &mut out);
    out
}

#[test]
fn neighbours_are_orthogonal() {
    assert_eq!(neighbours(6, 0), 1 << 1 | 1 << 6);
    assert_eq!(neighbours(6, 5), 1 << 4 | 1 << 11);
    assert_eq!(neighbours(6, 6), 1 | 1 << 7 | 1 << 12);
    assert_eq!(neighbours(6, 14), 1 << 8 | 1 << 13 | 1 << 15 | 1 << 20);
}

#[test]
fn the_capture_has_one_solution_when_foxes_lie() {
    let solution = mask(&CAPTURE_FOXES);
    assert_eq!(all_solutions(6, &CAPTURE, 16), vec![solution]);
    // The two burrows marked on it agree.
    assert_eq!(solution >> 12 & 1, 1);
    assert_eq!(solution >> 21 & 1, 0);
}

#[test]
fn the_second_capture_has_one_solution_too() {
    let all = all_solutions(6, &CAPTURE_2, 17);
    assert_eq!(all.len(), 1);
    assert_eq!(all[0] >> 32 & 1, 0, "its given burrow holds an owl");
}

#[test]
fn the_deductions_solve_the_capture() {
    assert!(capture().puzzle.suppositions().is_some());
}

#[test]
fn generated_grids_follow_the_rules_and_have_one_solution() {
    for size in [Size::Small, Size::Medium, Size::Large] {
        for (seed, level) in (0..60).zip(
            [Level::Easy, Level::Medium, Level::Hard]
                .into_iter()
                .cycle(),
        ) {
            let p = RenardsMenteurs::new(&Config { level, size }, 1, seed).puzzle;
            assert_eq!(p.clues.len(), size.side() * size.side());
            assert_eq!(p.solution.count_ones(), p.foxes);
            let suppositions = p.suppositions().expect("solvable without guessing");
            match level {
                Level::Easy => assert_eq!(suppositions, 0),
                Level::Medium => {
                    assert_eq!(p.given.count_ones(), 1);
                    assert!((1..=size.side() as u32).contains(&suppositions));
                }
                Level::Hard => {
                    assert_eq!(p.given, 0);
                    assert!(suppositions > size.side() as u32);
                }
            }
            for (cell, &clue) in p.clues.iter().enumerate() {
                let around = neighbours(p.side, cell);
                let truth = (around & p.solution).count_ones() == u32::from(clue);
                assert_eq!(truth, p.solution >> cell & 1 == 0, "burrow {cell}");
                assert!(u32::from(clue) <= around.count_ones());
            }
            // The burrows shown are part of the puzzle.
            let mut found = all_solutions(p.side, &p.clues, p.foxes);
            found.retain(|set| (set ^ p.solution) & p.given == 0);
            assert_eq!(found, vec![p.solution], "{size:?}, seed {seed}");
        }
    }
}

/// A log replays in the browser as it does natively: the draw is pinned.
#[test]
fn the_grid_of_a_seed_is_pinned() {
    let p = RenardsMenteurs::new(&Config::default(), 1, 7).puzzle;
    let clues: String = p.clues.iter().map(|c| char::from(b'0' + c)).collect();
    assert_eq!(
        (clues.as_str(), p.solution),
        ("110001041112303312242312303221212022", 46885284032)
    );
}

#[test]
fn marking_every_fox_wins_without_marking_the_owls() {
    let mut s = capture();
    let foxes: Vec<usize> = (0..36)
        .filter(|&c| s.puzzle.solution >> c & 1 == 1)
        .collect();
    for (n, &cell) in foxes.iter().enumerate() {
        assert_eq!(s.status, Status::Playing, "after {n} foxes");
        mark(&mut s, cell, Mark::Fox);
    }
    assert_eq!(s.status, Status::Won);
    assert!(RenardsMenteurs::pending(&s).is_empty());
    assert_eq!(RenardsMenteurs::outcome(&s), Some(Outcome::Ranked(vec![0])));
}

#[test]
fn one_fox_too_many_does_not_win_until_it_is_erased() {
    let mut s = capture();
    mark(&mut s, 2, Mark::Fox);
    for cell in (0..36).filter(|&c| mask(&CAPTURE_FOXES) >> c & 1 == 1) {
        mark(&mut s, cell, Mark::Fox);
    }
    assert_eq!(s.status, Status::Playing);
    mark(&mut s, 2, Mark::Blank);
    assert_eq!(s.status, Status::Won);
}

#[test]
fn a_given_burrow_is_marked_and_stays() {
    let mut s = RenardsMenteurs::new(&Config::default(), 1, 3);
    let cell = s.puzzle.given.trailing_zeros() as u8;
    assert_ne!(s.marks[usize::from(cell)], Mark::Blank);
    let erase = Action::Mark {
        cell,
        mark: Mark::Blank,
    };
    assert!(RenardsMenteurs::apply(&mut s, Seat(0), &erase).is_err());
    assert!(RenardsMenteurs::apply(&mut s, Seat(0), &Action::Clear).is_err());
}

#[test]
fn a_hint_first_corrects_a_wrong_mark() {
    let mut s = capture();
    mark(&mut s, 0, Mark::Fox);
    mark(&mut s, 2, Mark::Fox);
    RenardsMenteurs::apply(&mut s, Seat(0), &Action::Hint).unwrap();
    assert_eq!(s.marks[2], Mark::Owl);
    assert_eq!((s.fixed, s.hints), (1 << 2, 1));
}

#[test]
fn hints_alone_solve_any_grid() {
    for level in [Level::Easy, Level::Medium, Level::Hard] {
        for seed in 0..20 {
            let size = Size::Medium;
            let mut s = RenardsMenteurs::new(&Config { level, size }, 1, seed);
            while s.status == Status::Playing {
                RenardsMenteurs::apply(&mut s, Seat(0), &Action::Hint).expect("a hint");
            }
            assert_eq!(s.status, Status::Won);
        }
    }
}

#[test]
fn clearing_keeps_what_a_hint_gave() {
    let mut s = capture();
    RenardsMenteurs::apply(&mut s, Seat(0), &Action::Hint).unwrap();
    let kept = s.marks.clone();
    let free = kept.iter().rposition(|m| *m == Mark::Blank).unwrap();
    mark(&mut s, free, Mark::Owl);
    RenardsMenteurs::apply(&mut s, Seat(0), &Action::Clear).unwrap();
    assert_eq!(s.marks, kept);
}

#[test]
fn illegal_marks_change_nothing() {
    let mut s = capture();
    let before = serde_json::to_value(&s).unwrap();
    for (seat, cell, mark) in [
        (0, 36, Mark::Fox),
        (0, 255, Mark::Owl),
        (0, 0, Mark::Blank),
        (1, 0, Mark::Fox),
    ] {
        let action = Action::Mark { cell, mark };
        assert!(RenardsMenteurs::apply(&mut s, Seat(seat), &action).is_err());
    }
    assert_eq!(serde_json::to_value(&s).unwrap(), before);
}

#[test]
fn the_view_flags_marks_that_contradict_a_number() {
    let conflicts = |s: &State| RenardsMenteurs::view(s, Viewer::Seat(Seat(0))).conflicts;
    let mut s = capture();
    // An owl in the corner says 0: a fox beside it makes it lie.
    mark(&mut s, 0, Mark::Owl);
    assert!(conflicts(&s).is_empty());
    mark(&mut s, 1, Mark::Fox);
    assert_eq!(conflicts(&s), vec![0]);
    // A fox there lies, as it should.
    mark(&mut s, 0, Mark::Fox);
    assert!(conflicts(&s).is_empty());
    // Between two owls its 0 would be true; one owl is not enough to tell.
    mark(&mut s, 1, Mark::Owl);
    assert!(conflicts(&s).is_empty());
    mark(&mut s, 6, Mark::Owl);
    assert_eq!(conflicts(&s), vec![0]);
}

#[test]
fn the_solution_is_shown_only_at_the_end() {
    let mut s = capture();
    let view = serde_json::to_value(RenardsMenteurs::view(&s, Viewer::Spectator)).unwrap();
    assert!(view["solution"].is_null());
    assert_eq!(view["foxesMarked"], 0);
    RenardsMenteurs::apply(&mut s, Seat(0), &Action::GiveUp).unwrap();
    assert_eq!(s.status, Status::GaveUp);
    assert!(RenardsMenteurs::legal_actions(&s, Seat(0)).is_empty());
    let shown = RenardsMenteurs::view(&s, Viewer::Spectator).solution;
    assert_eq!(shown.expect("shown at the end").len(), 16);
}
