//! RULES.md, point by point.

use cloches_sifflets::puzzle::arrangements;
use cloches_sifflets::{
    Action, ClochesSifflets, Config, LineState, Mark, Puzzle, Size, State, Status,
};
use ludo_core::{Game, Outcome, Seat, Viewer};

const SIZES: [Size; 3] = [Size::Small, Size::Medium, Size::Large];

/// The clues of [C].
const ROWS: [&[u8]; 9] = [
    &[2, 1, 1],
    &[2, 1, 1],
    &[1, 1, 2],
    &[1, 4],
    &[2, 1, 1, 1],
    &[2, 2],
    &[1, 2],
    &[4, 2],
    &[2, 1, 1, 1],
];
const COLUMNS: [&[u8]; 9] = [
    &[2, 2],
    &[2, 2],
    &[2, 3, 1],
    &[2, 2],
    &[2, 1, 2],
    &[3, 1],
    &[2, 3, 1],
    &[2, 1, 2],
    &[2, 1],
];
/// Its answer, `B` for a bell.
const ANSWER: [&str; 9] = [
    "BB.B....B",
    "BB.B....B",
    "..B.B.BB.",
    "..B.BBBB.",
    "BB.B.B..B",
    "....BB.BB",
    "....B..BB",
    "BBBB.BB..",
    "BB.B.B..B",
];

fn capture() -> State {
    let solution = ANSWER
        .concat()
        .bytes()
        .map(|b| if b == b'B' { Mark::Bell } else { Mark::Whistle })
        .collect();
    State::fresh(Config::default(), Puzzle::of(9, solution))
}

fn play(s: &mut State, action: Action) {
    ClochesSifflets::apply(s, Seat(0), &action).expect("a legal action");
}

fn mark(s: &mut State, cell: usize, mark: Mark) {
    let cell = cell as u8;
    play(s, Action::Mark { cell, mark });
}

fn groups(cells: impl Iterator<Item = bool>) -> Vec<u8> {
    let text: String = cells.map(|c| if c { 'x' } else { ' ' }).collect();
    text.split_whitespace().map(|g| g.len() as u8).collect()
}

/// How many grids fit the clues (at most 2 counted), row after row: it
/// shares nothing with the solver.
fn solutions(p: &Puzzle) -> usize {
    fn search(p: &Puzzle, options: &[Vec<u32>], rows: &mut Vec<u32>) -> usize {
        let n = p.side;
        for col in 0..n {
            let got = groups(rows.iter().map(|r| r >> col & 1 == 0));
            let clue = &p.clues[n + col];
            let fits = if rows.len() == n {
                got == *clue
            } else {
                // The last group may still grow.
                got.len() <= clue.len()
                    && got.iter().zip(clue).enumerate().all(|(i, (g, c))| {
                        g == c
                            || (g < c && i + 1 == got.len() && rows.last().unwrap() >> col & 1 == 0)
                    })
            };
            if !fits {
                return 0;
            }
        }
        if rows.len() == n {
            return 1;
        }
        let mut total = 0;
        for &row in &options[rows.len()] {
            rows.push(row);
            total += search(p, options, rows);
            rows.pop();
            if total > 1 {
                break;
            }
        }
        total
    }
    let options: Vec<Vec<u32>> = (0..p.side)
        .map(|r| {
            (0..1u32 << p.side)
                .filter(|m| groups((0..p.side).map(|i| m >> i & 1 == 1)) == p.clues[r])
                .collect()
        })
        .collect();
    search(p, &options, &mut Vec::new())
}

#[test]
fn rows_count_bells_and_columns_count_whistles() {
    let p = capture().puzzle;
    let clues: Vec<&[u8]> = p.clues.iter().map(Vec::as_slice).collect();
    assert_eq!(clues, [ROWS, COLUMNS].concat());
}

#[test]
fn the_grid_of_the_capture_has_one_solution_found_by_logic() {
    let p = capture().puzzle;
    assert_eq!(solutions(&p), 1);
    assert!(p.solves());
}

#[test]
fn a_grid_with_two_solutions_is_refused() {
    let (b, w) = (Mark::Bell, Mark::Whistle);
    let p = Puzzle::of(2, vec![b, w, w, b]);
    assert_eq!(solutions(&p), 2);
    assert!(!p.solves());
}

/// The deduction against every filling of the line, tried one by one.
#[test]
fn a_line_keeps_what_all_its_arrangements_share() {
    let n = 6;
    for full in 0..1u32 << n {
        let clue = groups((0..n).map(|i| full >> i & 1 == 1));
        for inside in 0..1u32 << n {
            for outside in (0..1u32 << n).filter(|o| o & inside == 0) {
                let fits: Vec<u32> = (0..1u32 << n)
                    .filter(|m| m & inside == inside && m & outside == 0)
                    .filter(|m| groups((0..n).map(|i| m >> i & 1 == 1)) == clue)
                    .collect();
                let got = arrangements(&clue, n, inside, outside);
                assert_eq!(got.is_some(), !fits.is_empty());
                if let Some(c) = got {
                    assert_eq!(c.always, fits.iter().fold(!0, |a, m| a & m));
                    assert_eq!(c.sometimes, fits.iter().fold(0, |a, m| a | m));
                }
            }
        }
    }
}

#[test]
fn every_generated_grid_has_one_solution() {
    for size in SIZES {
        for seed in 0..40 {
            let p = ClochesSifflets::new(&Config { size }, 1, seed).puzzle;
            assert_eq!(p.side, size.side());
            assert!(p.solves());
            assert_eq!(solutions(&p), 1, "{size:?}, graine {seed}");
        }
    }
}

/// A grid must be the same in the browser and here.
#[test]
fn the_grid_of_a_seed_is_pinned() {
    let p = ClochesSifflets::new(&Config { size: Size::Small }, 1, 1).puzzle;
    let text: String = p
        .solution
        .iter()
        .map(|m| if *m == Mark::Bell { 'B' } else { '.' })
        .collect();
    assert_eq!(text, "B.B....BB.B.BB..B........B..BBBBBB.B");
}

#[test]
fn filling_the_grid_right_wins() {
    let mut s = capture();
    for cell in 0..81 {
        assert_eq!(s.status, Status::Playing);
        let right = s.puzzle.solution[cell];
        mark(&mut s, cell, right);
    }
    assert_eq!(s.status, Status::Won);
    assert!(ClochesSifflets::pending(&s).is_empty());
    assert_eq!(ClochesSifflets::outcome(&s), Some(Outcome::Ranked(vec![0])));
}

#[test]
fn a_met_clue_fills_its_line() {
    let mut s = capture();
    let fill = Action::Fill { line: 0 };
    assert!(ClochesSifflets::apply(&mut s, Seat(0), &fill).is_err());
    for cell in [0, 1, 3, 8] {
        mark(&mut s, cell, Mark::Bell);
    }
    play(&mut s, fill.clone());
    assert_eq!(s.marks[..9], s.puzzle.solution[..9]);
    assert!(ClochesSifflets::apply(&mut s, Seat(0), &fill).is_err());

    // The first column counts whistles: its blanks become bells.
    let mut s = capture();
    for row in [2, 3, 5, 6] {
        mark(&mut s, row * 9, Mark::Whistle);
    }
    play(&mut s, Action::Fill { line: 9 });
    assert!((0..9).all(|r| s.marks[r * 9] == s.puzzle.solution[r * 9]));
}

#[test]
fn hints_alone_solve_every_grid() {
    for size in SIZES {
        for seed in 0..5 {
            let mut s = ClochesSifflets::new(&Config { size }, 1, seed);
            while s.status == Status::Playing {
                play(&mut s, Action::Hint);
            }
            assert_eq!(s.status, Status::Won);
        }
    }
}

#[test]
fn a_hint_mends_a_wrong_mark_first_and_stays() {
    let mut s = capture();
    mark(&mut s, 40, Mark::Bell);
    mark(&mut s, 0, Mark::Bell);
    play(&mut s, Action::Hint);
    assert_eq!((s.marks[40], &s.hinted[..]), (Mark::Whistle, &[40][..]));
    let erase = Action::Mark {
        cell: 40,
        mark: Mark::Blank,
    };
    assert!(ClochesSifflets::apply(&mut s, Seat(0), &erase).is_err());
    play(&mut s, Action::Clear);
    assert_eq!((s.marks[40], s.marks[0]), (Mark::Whistle, Mark::Blank));
    assert!(ClochesSifflets::apply(&mut s, Seat(0), &Action::Clear).is_err());
}

#[test]
fn illegal_actions_change_nothing() {
    let mut s = capture();
    let before = serde_json::to_value(&s).unwrap();
    let blank = |cell| Action::Mark {
        cell,
        mark: Mark::Blank,
    };
    for (seat, action) in [
        (1, Action::Hint),
        (0, blank(0)),
        (0, blank(81)),
        (0, Action::Fill { line: 18 }),
        (0, Action::Clear),
    ] {
        assert!(ClochesSifflets::apply(&mut s, Seat(seat), &action).is_err());
    }
    assert_eq!(serde_json::to_value(&s).unwrap(), before);
}

#[test]
fn the_view_tells_met_and_impossible_clues() {
    let row = |s: &State| ClochesSifflets::view(s, Viewer::Seat(Seat(0))).rows[0].state;
    let mut s = capture();
    assert_eq!(row(&s), LineState::Open);
    for cell in [0, 1, 3, 5] {
        mark(&mut s, cell, Mark::Bell);
    }
    // Met, though not the answer: the view does not tell.
    assert_eq!(row(&s), LineState::Done);
    mark(&mut s, 2, Mark::Bell);
    assert_eq!(row(&s), LineState::Broken);
}

#[test]
fn the_solution_shows_only_at_the_end() {
    let mut s = capture();
    let view = |s: &State| ClochesSifflets::view(s, Viewer::Spectator);
    assert!(view(&s).solution.is_none());
    play(&mut s, Action::GiveUp);
    assert_eq!(s.status, Status::GaveUp);
    assert!(ClochesSifflets::legal_actions(&s, Seat(0)).is_empty());
    assert_eq!(view(&s).solution, Some(s.puzzle.solution.clone()));
}
