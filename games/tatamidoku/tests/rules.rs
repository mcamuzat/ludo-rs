//! RULES.md, point by point.

use ludo_core::{Game, Outcome, Seat, Viewer};
use tatamidoku::puzzle::neighbours;
use tatamidoku::{Action, Config, Level, Puzzle, Size, State, Status, Tatamidoku};

const SIZES: [Size; 6] = [
    Size::Side6,
    Size::Side8,
    Size::Side9,
    Size::Side10,
    Size::Side12,
    Size::Side15,
];
const LEVELS: [Level; 3] = [Level::Easy, Level::Normal, Level::Hard];

fn new(level: Level, size: Size, seed: u64) -> State {
    Tatamidoku::new(&Config { level, size }, 1, seed)
}

fn act(s: &mut State, action: Action) {
    Tatamidoku::apply(s, Seat(0), &action).expect("a legal action");
}

fn write(s: &mut State, cell: usize, value: u8) {
    let cell = cell as u8;
    act(s, Action::Write { cell, value });
}

fn conflicts(s: &State) -> Vec<u8> {
    Tatamidoku::view(s, Viewer::Seat(Seat(0))).conflicts
}

/// May `v` go in `cell`? Written from the rules, apart from the solver.
fn allowed(p: &Puzzle, values: &[u8], cell: usize, v: u8) -> bool {
    let side = p.side();
    let same = |c: usize| c != cell && values[c] == v;
    let row = (0..side).filter(|i| same(cell / side * side + i)).count();
    let col = (0..side).filter(|i| same(cell % side + i * side)).count();
    row < p.repeats.into()
        && col < p.repeats.into()
        && !neighbours(side, cell).into_iter().any(same)
        && !(0..values.len()).any(|c| p.mats[c] == p.mats[cell] && same(c))
}

/// Counts the solutions up to 2, by plain search on the tightest cell.
fn solutions(p: &Puzzle, values: &mut Vec<u8>) -> u32 {
    let mut best: Option<(usize, Vec<u8>)> = None;
    for cell in (0..values.len()).filter(|&c| values[c] == 0) {
        let fit: Vec<u8> = (1..=p.mat_size)
            .filter(|&v| allowed(p, values, cell, v))
            .collect();
        if best.as_ref().is_none_or(|(_, b)| fit.len() < b.len()) {
            best = Some((cell, fit));
        }
    }
    let Some((cell, fit)) = best else { return 1 };
    let mut found = 0;
    for v in fit {
        values[cell] = v;
        found += solutions(p, values);
        values[cell] = 0;
        if found > 1 {
            break;
        }
    }
    found
}

#[test]
fn grids_follow_the_rules() {
    for size in SIZES {
        for level in LEVELS {
            let p = new(level, size, 5).puzzle;
            let (mat_size, repeats) = size.shape();
            let side = p.side();
            assert_eq!(side, mat_size * repeats);
            for mat in 0..side * repeats {
                let cells: Vec<usize> = (0..side * side)
                    .filter(|&c| usize::from(p.mats[c]) == mat)
                    .collect();
                assert_eq!(cells.len(), mat_size);
                let stride = cells[1] - cells[0];
                assert!(
                    stride == side || stride == 1 && cells[0] / side == cells[mat_size - 1] / side
                );
                assert!(cells.windows(2).all(|w| w[1] - w[0] == stride));
            }
            for cell in 0..side * side {
                assert!(allowed(&p, &p.solution, cell, p.solution[cell]));
                assert!((1..=p.mat_size).contains(&p.solution[cell]));
                assert!(p.clues[cell] == 0 || p.clues[cell] == p.solution[cell]);
            }
        }
    }
}

#[test]
fn grids_have_one_solution() {
    for size in [Size::Side6, Size::Side8, Size::Side9] {
        for level in LEVELS {
            for seed in 0..15 {
                let p = new(level, size, seed).puzzle;
                let found = solutions(&p, &mut p.clues.clone());
                assert_eq!(found, 1, "{size:?}, {level:?}, seed {seed}");
            }
        }
    }
}

#[test]
fn levels_ask_for_what_they_say() {
    for size in [Size::Side6, Size::Side9, Size::Side10] {
        for seed in 0..10 {
            assert!(new(Level::Easy, size, seed).puzzle.is_plain());
            assert!(new(Level::Normal, size, seed).puzzle.is_logical());
            assert!(!new(Level::Hard, size, seed).puzzle.is_logical());
        }
    }
}

/// A log replays in the browser as it does natively: the draw is pinned.
#[test]
fn the_grid_of_a_seed_is_pinned() {
    let p = new(Level::Hard, Size::Side6, 7).puzzle;
    let text = |cells: &[u8]| -> String { cells.iter().map(|v| v.to_string()).collect() };
    assert_eq!(
        (text(&p.clues), text(&p.solution)),
        (
            "000000000003000020000000000003003000".into(),
            "131232212313323121231312312123123231".into()
        )
    );
}

#[test]
fn filling_the_grid_wins() {
    let mut s = new(Level::Hard, Size::Side6, 1);
    for cell in 0..36 {
        if s.puzzle.clues[cell] == 0 {
            assert_eq!(s.status, Status::Playing);
            let value = s.puzzle.solution[cell];
            write(&mut s, cell, value);
        }
    }
    assert_eq!(s.status, Status::Won);
    assert!(Tatamidoku::pending(&s).is_empty());
    assert_eq!(Tatamidoku::outcome(&s), Some(Outcome::Ranked(vec![0])));
}

#[test]
fn each_broken_rule_is_flagged() {
    // Three upright mats over three, twice, side by side: columns repeat
    // within a mat only.
    let mats: Vec<u8> = (0..36).map(|c| (c / 18 * 6 + c % 6) as u8).collect();
    let puzzle = Puzzle {
        mat_size: 3,
        repeats: 2,
        mats,
        solution: vec![0; 36],
        clues: vec![0; 36],
    };
    let blank = State::fresh(Config::default(), puzzle);
    let with = |cells: &[usize]| {
        let mut s = blank.clone();
        cells.iter().for_each(|&c| write(&mut s, c, 1));
        conflicts(&s)
    };
    assert_eq!(with(&[0, 1]), vec![0, 1], "side by side");
    assert_eq!(with(&[0, 12]), vec![0, 12], "twice in a mat");
    assert!(with(&[0, 7]).is_empty(), "diagonals are fine");
    assert!(
        with(&[0, 2]).is_empty(),
        "twice in a row is the right number"
    );
    assert_eq!(with(&[0, 2, 4]), vec![0, 2, 4], "three times in a row");
}

#[test]
fn illegal_writes_change_nothing() {
    let mut s = new(Level::Normal, Size::Side6, 2);
    let given = s.puzzle.clues.iter().position(|&v| v != 0).unwrap() as u8;
    let empty = s.puzzle.clues.iter().position(|&v| v == 0).unwrap() as u8;
    let before = serde_json::to_value(&s).unwrap();
    for (seat, cell, value) in [
        (0, 36, 1),
        (0, 255, 1),
        (0, empty, 4),
        (0, empty, 0),
        (0, given, 0),
        (1, empty, 1),
    ] {
        let action = Action::Write { cell, value };
        assert!(Tatamidoku::apply(&mut s, Seat(seat), &action).is_err());
    }
    assert!(Tatamidoku::apply(&mut s, Seat(0), &Action::Clear).is_err());
    assert_eq!(serde_json::to_value(&s).unwrap(), before);
}

#[test]
fn a_hint_corrects_a_wrong_number_first_and_stays() {
    let mut s = new(Level::Normal, Size::Side6, 2);
    let cell = s.puzzle.clues.iter().rposition(|&v| v == 0).unwrap();
    let right = s.puzzle.solution[cell];
    write(&mut s, cell, right % 3 + 1);
    act(&mut s, Action::Hint);
    assert_eq!(s.values[cell], right);
    assert_eq!(s.hinted, vec![cell as u8]);
    let erase = Action::Write {
        cell: cell as u8,
        value: 0,
    };
    assert!(Tatamidoku::apply(&mut s, Seat(0), &erase).is_err());
}

#[test]
fn hints_alone_solve_the_grid_but_not_at_level_hard() {
    for level in [Level::Easy, Level::Normal] {
        let mut s = new(level, Size::Side9, 4);
        while s.status == Status::Playing {
            act(&mut s, Action::Hint);
        }
        assert_eq!(s.status, Status::Won);
    }
    let mut s = new(Level::Hard, Size::Side6, 4);
    assert!(!Tatamidoku::legal_actions(&s, Seat(0)).contains(&Action::Hint));
    assert!(Tatamidoku::apply(&mut s, Seat(0), &Action::Hint).is_err());
}

#[test]
fn clearing_keeps_the_clues_and_the_hints() {
    let mut s = new(Level::Normal, Size::Side6, 3);
    act(&mut s, Action::Hint);
    let kept = s.values.clone();
    let cell = kept.iter().position(|&v| v == 0).unwrap();
    write(&mut s, cell, 1);
    act(&mut s, Action::Clear);
    assert_eq!(s.values, kept);
}

#[test]
fn the_solution_is_shown_only_at_the_end() {
    let mut s = new(Level::Hard, Size::Side6, 3);
    let view = serde_json::to_value(Tatamidoku::view(&s, Viewer::Spectator)).unwrap();
    assert!(view["solution"].is_null());
    assert_eq!(view["matSize"], 3);
    act(&mut s, Action::GiveUp);
    assert!(Tatamidoku::legal_actions(&s, Seat(0)).is_empty());
    let shown = Tatamidoku::view(&s, Viewer::Spectator).solution;
    assert_eq!(shown, Some(s.puzzle.solution));
}
