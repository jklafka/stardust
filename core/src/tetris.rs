//! Tetris, played with the same themes as the merge game. Pieces fall into a
//! 10x20 well and full rows clear, as in standard Tetris. Themes only change how
//! it looks: each piece is drawn as one of the theme's tiers, and each level is
//! a step up the theme's tier ladder, so reaching the top level shows the
//! theme's win message.
//!
//! Time is passed in through `Tetris::tick`, so the rules never read a clock
//! and tests can play a game exactly.

use crate::tree::Unlocks;
use crate::{MAX_RANK, Rng, THEMES, Theme};
use std::collections::VecDeque;

/// Stable identifier, used where a mode id would be: the saved board choice
/// and the best score's key.
pub const ID: &str = "tetris";
/// The name players see in the board picker.
pub const NAME: &str = "Tetris";

/// Columns in the well.
pub const WIDTH: usize = 10;
/// Visible rows in the well.
pub const HEIGHT: usize = 20;
/// Rows above the visible well where pieces appear.
const HIDDEN: usize = 2;
const ROWS: usize = HEIGHT + HIDDEN;

/// Upcoming pieces the player can see.
pub const PREVIEW: usize = 3;
/// Lines cleared to go up a level.
pub const LINES_PER_LEVEL: u32 = 10;
/// Reaching this level means reaching the theme's top tier, which shows the
/// win message. Play goes on after it.
pub const WIN_LEVEL: u32 = MAX_RANK as u32;

/// How long a piece may rest on the stack before it locks.
pub const LOCK_DELAY_MS: u32 = 500;
/// How many times moving or rotating a resting piece restarts its lock delay,
/// so a piece can't be kept from locking forever.
pub const MAX_LOCK_RESETS: u32 = 15;

/// Milliseconds per row of fall for each level from 1, following the standard
/// Tetris curve. Pieces stop speeding up after the last entry: the maintainer
/// finds fast motion uncomfortable, so the speed is capped for now.
const GRAVITY_MS: [u32; 8] = [1000, 793, 618, 473, 355, 262, 190, 135];

/// The highest level that still falls faster than the one before it.
pub const MAX_GRAVITY_LEVEL: u32 = GRAVITY_MS.len() as u32;

/// Points for clearing 0 to 4 lines at once, times the level.
const LINE_POINTS: [u32; 5] = [0, 100, 300, 500, 800];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Piece {
    I,
    O,
    T,
    S,
    Z,
    J,
    L,
}

/// The tier each piece is drawn as, in `Piece::ALL` order. The same in every
/// theme: a test checks that these tiers have clearly different colors in
/// each one. The top tier is left out, since it's the prize for winning.
const PIECE_TIERS: [usize; 7] = [0, 2, 4, 6, 8, 9, 10];

impl Piece {
    pub const ALL: [Piece; 7] = [
        Piece::I,
        Piece::O,
        Piece::T,
        Piece::S,
        Piece::Z,
        Piece::J,
        Piece::L,
    ];

    /// The piece's position in `Piece::ALL`.
    pub fn index(self) -> usize {
        self as usize
    }

    /// The index into a theme's `tiers` and `facts` this piece is drawn as.
    pub fn tier(self) -> usize {
        PIECE_TIERS[self.index()]
    }

    /// The side of the square the piece rotates in.
    fn box_size(self) -> i32 {
        match self {
            Piece::I => 4,
            Piece::O => 2,
            _ => 3,
        }
    }

    /// Cells in the piece's box, as (row, column), in its spawn orientation.
    fn spawn_cells(self) -> [(i32, i32); 4] {
        match self {
            Piece::I => [(1, 0), (1, 1), (1, 2), (1, 3)],
            Piece::O => [(0, 0), (0, 1), (1, 0), (1, 1)],
            Piece::T => [(0, 1), (1, 0), (1, 1), (1, 2)],
            Piece::S => [(0, 1), (0, 2), (1, 0), (1, 1)],
            Piece::Z => [(0, 0), (0, 1), (1, 1), (1, 2)],
            Piece::J => [(0, 0), (1, 0), (1, 1), (1, 2)],
            Piece::L => [(0, 2), (1, 0), (1, 1), (1, 2)],
        }
    }

    /// Cells in the piece's box, as (row, column), in the orientation it
    /// appears in, for drawing it on its own.
    pub fn shape(self) -> [(usize, usize); 4] {
        self.spawn_cells().map(|(r, c)| (r as usize, c as usize))
    }

    /// Cells in the piece's box after `rotation` quarter turns clockwise.
    fn cells(self, rotation: u8) -> [(i32, i32); 4] {
        let n = self.box_size();
        let mut cells = self.spawn_cells();
        for _ in 0..rotation % 4 {
            for cell in &mut cells {
                *cell = (cell.1, n - 1 - cell.0);
            }
        }
        cells
    }

    /// The column of the left edge of the piece's box when it appears.
    fn spawn_column(self) -> i32 {
        match self {
            Piece::O => 4,
            _ => 3,
        }
    }
}

/// Whether a theme can be played in Tetris, whose levels climb all 12 tiers.
/// Themes with 11 tiers can't.
pub fn theme_fits(theme: &Theme) -> bool {
    theme.supports_top_rank(MAX_RANK)
}

/// The level's index into a theme's `tiers` and `facts`. Levels past the top
/// tier stay on it.
pub fn level_tier(level: u32) -> usize {
    level.clamp(1, WIN_LEVEL) as usize - 1
}

/// Milliseconds per row of fall at a level.
pub fn gravity_ms(level: u32) -> u32 {
    GRAVITY_MS[level.clamp(1, MAX_GRAVITY_LEVEL) as usize - 1]
}

/// Wall kicks from the standard rotation system, as (columns right, rows up),
/// for turning clockwise out of each rotation. Turning counterclockwise into a
/// rotation uses the same kicks reversed.
const KICKS: [[(i32, i32); 5]; 4] = [
    [(0, 0), (-1, 0), (-1, 1), (0, -2), (-1, -2)],
    [(0, 0), (1, 0), (1, -1), (0, 2), (1, 2)],
    [(0, 0), (1, 0), (1, 1), (0, -2), (1, -2)],
    [(0, 0), (-1, 0), (-1, -1), (0, 2), (-1, 2)],
];
const I_KICKS: [[(i32, i32); 5]; 4] = [
    [(0, 0), (-2, 0), (1, 0), (-2, -1), (1, 2)],
    [(0, 0), (-1, 0), (2, 0), (-1, 2), (2, -1)],
    [(0, 0), (2, 0), (-1, 0), (2, 1), (-1, -2)],
    [(0, 0), (1, 0), (-2, 0), (1, -2), (-2, 1)],
];

/// What the player can do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Left,
    Right,
    /// Moves the piece down a row, for a point.
    SoftDrop,
    /// Drops the piece as far as it goes and locks it, for two points a row.
    HardDrop,
    RotateClockwise,
    RotateCounterclockwise,
    /// Swaps the piece with the held one, once per piece.
    Hold,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Active {
    piece: Piece,
    rotation: u8,
    /// The top-left corner of the piece's box, in well rows (hidden included).
    row: i32,
    col: i32,
}

impl Active {
    fn cells(&self) -> [(i32, i32); 4] {
        self.piece
            .cells(self.rotation)
            .map(|(r, c)| (self.row + r, self.col + c))
    }

    fn shifted(&self, rows: i32, cols: i32) -> Active {
        Active {
            row: self.row + rows,
            col: self.col + cols,
            ..*self
        }
    }
}

pub struct Tetris {
    /// Piece index plus one for each settled cell, 0 for empty. The first
    /// `HIDDEN` rows are above the visible well.
    well: [[u8; WIDTH]; ROWS],
    active: Active,
    held: Option<Piece>,
    /// The current piece came out of hold, so it can't go back in.
    hold_used: bool,
    queue: VecDeque<Piece>,
    pub score: u32,
    /// The best Tetris score.
    pub best: u32,
    pub lines: u32,
    /// The top level has been reached.
    pub won: bool,
    /// The player acknowledged the win message and kept playing.
    pub continued: bool,
    /// Index into `THEMES`.
    pub theme: usize,
    started: bool,
    paused: bool,
    over: bool,
    /// Pieces locked in this game.
    locks: u32,
    /// Visible rows the last lock cleared, from the top, as they were before
    /// clearing, so a page can fade them.
    cleared: Vec<usize>,
    gravity_elapsed: u32,
    lock_elapsed: u32,
    lock_resets: u32,
    /// The lowest row the piece has reached, which restarts its lock resets.
    lowest_row: i32,
    rng: Rng,
}

impl Tetris {
    /// A game that waits for the player's first action, or `start`, before
    /// pieces begin to fall.
    pub fn new(seed: u64, best: u32) -> Self {
        let mut game = Tetris {
            well: [[0; WIDTH]; ROWS],
            active: Active {
                piece: Piece::I,
                rotation: 0,
                row: 0,
                col: 0,
            },
            held: None,
            hold_used: false,
            queue: VecDeque::new(),
            score: 0,
            best,
            lines: 0,
            won: false,
            continued: false,
            theme: 0,
            started: false,
            paused: false,
            over: false,
            locks: 0,
            cleared: Vec::new(),
            gravity_elapsed: 0,
            lock_elapsed: 0,
            lock_resets: 0,
            lowest_row: 0,
            rng: Rng(seed),
        };
        game.reset();
        game
    }

    /// Starts a new game, keeping the best score and the theme.
    pub fn reset(&mut self) {
        self.well = [[0; WIDTH]; ROWS];
        self.held = None;
        self.hold_used = false;
        self.queue.clear();
        self.score = 0;
        self.lines = 0;
        self.won = false;
        self.continued = false;
        self.started = false;
        self.paused = false;
        self.over = false;
        self.locks = 0;
        self.cleared.clear();
        let piece = self.next_piece();
        self.spawn(piece);
    }

    pub fn theme(&self) -> &'static Theme {
        &THEMES[self.theme]
    }

    /// Chooses a theme by index. Out-of-range values and themes that don't
    /// fit Tetris (see `theme_fits`) are ignored.
    pub fn set_theme(&mut self, index: usize) {
        if THEMES.get(index).is_some_and(theme_fits) {
            self.theme = index;
        }
    }

    /// Themes may change before the game starts, when it's over, and while the
    /// win message shows, as in the merge game.
    pub fn can_switch_theme(&self) -> bool {
        !self.started || self.over || self.showing_win()
    }

    /// Boards may change when themes may. Changing one starts a new game.
    pub fn can_switch_mode(&self) -> bool {
        self.can_switch_theme()
    }

    /// Themes in the theme tree may be unlocked when themes may be switched,
    /// as in the merge game.
    pub fn can_unlock(&self) -> bool {
        self.can_switch_theme()
    }

    /// Unlocks a node of the theme tree, spending its cost, if the game allows
    /// unlocking now and the node can be unlocked. Returns whether it was.
    pub fn unlock(&self, unlocks: &mut Unlocks, node: usize) -> bool {
        self.can_unlock() && unlocks.unlock(node)
    }

    pub fn level(&self) -> u32 {
        1 + self.lines / LINES_PER_LEVEL
    }

    pub fn started(&self) -> bool {
        self.started
    }

    pub fn paused(&self) -> bool {
        self.paused
    }

    pub fn over(&self) -> bool {
        self.over
    }

    pub fn showing_win(&self) -> bool {
        self.won && !self.continued
    }

    /// Pieces locked in this game. Rises by one with each lock, so a page can
    /// tell when to read `cleared`.
    pub fn locks(&self) -> u32 {
        self.locks
    }

    /// Visible rows the last lock cleared, from the top, before they were
    /// removed.
    pub fn cleared(&self) -> &[usize] {
        &self.cleared
    }

    /// Pieces fall only while this is true.
    fn running(&self) -> bool {
        self.started && !self.paused && !self.over && !self.showing_win()
    }

    /// Lets pieces begin to fall. Any action also starts the game.
    pub fn start(&mut self) {
        self.started = true;
    }

    /// Pauses or resumes a game in progress. Returns true if it changed.
    pub fn set_paused(&mut self, paused: bool) -> bool {
        if !self.started || self.over || self.paused == paused {
            return false;
        }
        self.paused = paused;
        true
    }

    /// Dismisses the win message so play goes on.
    pub fn continue_playing(&mut self) {
        if self.won {
            self.continued = true;
        }
    }

    /// The settled piece at a visible cell, from the top-left.
    pub fn cell(&self, row: usize, col: usize) -> Option<Piece> {
        let value = *self.well.get(row + HIDDEN)?.get(col)?;
        value.checked_sub(1).map(|i| Piece::ALL[i as usize])
    }

    /// The falling piece.
    pub fn piece(&self) -> Piece {
        self.active.piece
    }

    /// The falling piece's cells as visible (row, column). Rows above the
    /// visible well are negative.
    pub fn piece_cells(&self) -> [(i32, i32); 4] {
        Self::visible(self.active.cells())
    }

    /// Where the falling piece would land, as visible (row, column).
    pub fn ghost_cells(&self) -> [(i32, i32); 4] {
        Self::visible(self.landing().cells())
    }

    fn visible(cells: [(i32, i32); 4]) -> [(i32, i32); 4] {
        cells.map(|(r, c)| (r - HIDDEN as i32, c))
    }

    pub fn held(&self) -> Option<Piece> {
        self.held
    }

    /// Whether the held piece can be swapped in now.
    pub fn can_hold(&self) -> bool {
        !self.hold_used
    }

    /// The next pieces, soonest first.
    pub fn preview(&self) -> impl Iterator<Item = Piece> + '_ {
        self.queue.iter().copied().take(PREVIEW)
    }

    /// Does what the player asked. Returns true if anything changed. Nothing
    /// happens while paused, over or showing the win message.
    pub fn act(&mut self, action: Action) -> bool {
        if self.paused || self.over || self.showing_win() {
            return false;
        }
        self.started = true;
        match action {
            Action::Left => self.shift(-1),
            Action::Right => self.shift(1),
            Action::SoftDrop => {
                let moved = self.fall();
                if moved {
                    self.add_score(1);
                    self.gravity_elapsed = 0;
                }
                moved
            }
            Action::HardDrop => {
                let landing = self.landing();
                let rows = (landing.row - self.active.row) as u32;
                self.active = landing;
                self.add_score(2 * rows);
                self.lock();
                true
            }
            Action::RotateClockwise => self.rotate(true),
            Action::RotateCounterclockwise => self.rotate(false),
            Action::Hold => self.hold(),
        }
    }

    /// Lets `ms` milliseconds of play pass: pieces fall and rest on the stack
    /// until they lock. Nothing happens unless the game is running.
    pub fn tick(&mut self, ms: u32) {
        if !self.running() {
            return;
        }
        let interval = gravity_ms(self.level());
        self.gravity_elapsed += ms;
        while self.gravity_elapsed >= interval {
            self.gravity_elapsed -= interval;
            if !self.fall() {
                self.gravity_elapsed = 0;
            }
        }
        if self.grounded() {
            self.lock_elapsed += ms;
            if self.lock_elapsed >= LOCK_DELAY_MS {
                self.lock();
            }
        } else {
            self.lock_elapsed = 0;
        }
    }

    fn fits(&self, piece: &Active) -> bool {
        piece.cells().iter().all(|&(r, c)| {
            (0..ROWS as i32).contains(&r)
                && (0..WIDTH as i32).contains(&c)
                && self.well[r as usize][c as usize] == 0
        })
    }

    fn grounded(&self) -> bool {
        !self.fits(&self.active.shifted(1, 0))
    }

    fn landing(&self) -> Active {
        let mut landing = self.active;
        while self.fits(&landing.shifted(1, 0)) {
            landing = landing.shifted(1, 0);
        }
        landing
    }

    /// Moves the piece down a row if it can.
    fn fall(&mut self) -> bool {
        let moved = self.active.shifted(1, 0);
        if !self.fits(&moved) {
            return false;
        }
        self.active = moved;
        self.lock_elapsed = 0;
        if moved.row > self.lowest_row {
            self.lowest_row = moved.row;
            self.lock_resets = 0;
        }
        true
    }

    fn shift(&mut self, cols: i32) -> bool {
        let moved = self.active.shifted(0, cols);
        self.place(moved)
    }

    fn rotate(&mut self, clockwise: bool) -> bool {
        let from = self.active.rotation;
        let to = if clockwise {
            (from + 1) % 4
        } else {
            (from + 3) % 4
        };
        let table = match self.active.piece {
            Piece::O => return false,
            Piece::I => &I_KICKS,
            _ => &KICKS,
        };
        // Kicks for a counterclockwise turn are the clockwise ones back, reversed.
        let (kicks, sign) = if clockwise {
            (&table[from as usize], 1)
        } else {
            (&table[to as usize], -1)
        };
        for &(right, up) in kicks {
            let turned = Active {
                rotation: to,
                row: self.active.row - up * sign,
                col: self.active.col + right * sign,
                ..self.active
            };
            if self.place(turned) {
                return true;
            }
        }
        false
    }

    /// Puts the piece somewhere else if it fits there, restarting its lock
    /// delay if it was resting or now is.
    fn place(&mut self, moved: Active) -> bool {
        if !self.fits(&moved) {
            return false;
        }
        let was_grounded = self.grounded();
        self.active = moved;
        if moved.row > self.lowest_row {
            self.lowest_row = moved.row;
            self.lock_resets = 0;
        }
        if (was_grounded || self.grounded()) && self.lock_resets < MAX_LOCK_RESETS {
            self.lock_resets += 1;
            self.lock_elapsed = 0;
        }
        true
    }

    fn hold(&mut self) -> bool {
        if self.hold_used {
            return false;
        }
        let current = self.active.piece;
        let next = match self.held.take() {
            Some(piece) => piece,
            None => self.next_piece(),
        };
        self.held = Some(current);
        self.spawn(next);
        self.hold_used = true;
        true
    }

    /// Takes the next piece, refilling the queue a shuffled bag of all seven
    /// at a time, so no piece is ever long in coming.
    fn next_piece(&mut self) -> Piece {
        while self.queue.len() <= PREVIEW {
            let mut bag = Piece::ALL;
            for i in (1..bag.len()).rev() {
                bag.swap(i, self.rng.below(i + 1));
            }
            self.queue.extend(bag);
        }
        self.queue.pop_front().expect("the queue was just filled")
    }

    /// Brings in a piece above the well and drops it a row if there's room.
    /// The game is over if it doesn't fit.
    fn spawn(&mut self, piece: Piece) {
        self.active = Active {
            piece,
            rotation: 0,
            row: 0,
            col: piece.spawn_column(),
        };
        self.gravity_elapsed = 0;
        self.lock_elapsed = 0;
        self.lock_resets = 0;
        self.lowest_row = 0;
        if !self.fits(&self.active) {
            self.over = true;
            return;
        }
        self.fall();
    }

    fn add_score(&mut self, points: u32) {
        self.score += points;
        self.best = self.best.max(self.score);
    }

    /// Settles the piece, clears full rows and brings in the next piece. The
    /// game is over if the piece settled entirely above the visible well.
    fn lock(&mut self) {
        let cells = self.active.cells();
        for &(r, c) in &cells {
            self.well[r as usize][c as usize] = self.active.piece.index() as u8 + 1;
        }
        self.locks += 1;
        self.hold_used = false;

        let full: Vec<usize> = (0..ROWS)
            .filter(|&r| self.well[r].iter().all(|&v| v != 0))
            .collect();
        let level = self.level();
        for &r in &full {
            for above in (1..=r).rev() {
                self.well[above] = self.well[above - 1];
            }
            self.well[0] = [0; WIDTH];
        }
        self.cleared = full.iter().filter_map(|&r| r.checked_sub(HIDDEN)).collect();
        self.lines += full.len() as u32;
        self.add_score(LINE_POINTS[full.len().min(4)] * level);
        if !self.won && self.level() >= WIN_LEVEL {
            self.won = true;
        }

        if cells.iter().all(|&(r, _)| r < HIDDEN as i32) {
            self.over = true;
            return;
        }
        let piece = self.next_piece();
        self.spawn(piece);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::MODES;
    use std::collections::HashSet;

    /// A started game whose well's bottom rows are drawn with `#` for a
    /// settled cell and `.` for an empty one, and whose falling piece is
    /// `piece`, just appeared.
    fn game_with(piece: Piece, bottom: &[&str]) -> Tetris {
        let mut game = Tetris::new(1, 0);
        game.start();
        for (i, line) in bottom.iter().enumerate() {
            let r = ROWS - bottom.len() + i;
            for (c, ch) in line.chars().enumerate() {
                game.well[r][c] = if ch == '#' { 1 } else { 0 };
            }
        }
        game.spawn(piece);
        game
    }

    fn sorted(mut cells: [(i32, i32); 4]) -> [(i32, i32); 4] {
        cells.sort();
        cells
    }

    #[test]
    fn four_turns_bring_every_piece_back() {
        for piece in Piece::ALL {
            assert_eq!(sorted(piece.cells(4)), sorted(piece.cells(0)), "{piece:?}");
            for rotation in 0..4 {
                let cells: HashSet<_> = piece.cells(rotation).into_iter().collect();
                assert_eq!(cells.len(), 4);
                let n = piece.box_size();
                assert!(
                    cells
                        .iter()
                        .all(|&(r, c)| r >= 0 && r < n && c >= 0 && c < n)
                );
            }
        }
    }

    #[test]
    fn turns_match_the_standard_rotation_system() {
        // T pointing right, then down.
        assert_eq!(
            sorted(Piece::T.cells(1)),
            sorted([(0, 1), (1, 1), (1, 2), (2, 1)])
        );
        assert_eq!(
            sorted(Piece::T.cells(2)),
            sorted([(1, 0), (1, 1), (1, 2), (2, 1)])
        );
        // I stands in its box's third column after one clockwise turn.
        assert_eq!(
            sorted(Piece::I.cells(1)),
            sorted([(0, 2), (1, 2), (2, 2), (3, 2)])
        );
    }

    #[test]
    fn pieces_come_in_bags_of_all_seven() {
        let mut game = Tetris::new(42, 0);
        let mut seen = vec![game.piece()];
        while seen.len() < 21 {
            seen.push(game.next_piece());
        }
        for bag in seen.chunks(7) {
            let kinds: HashSet<_> = bag.iter().collect();
            assert_eq!(kinds.len(), 7, "{bag:?}");
        }
    }

    #[test]
    fn the_same_seed_deals_the_same_pieces() {
        let deal = |seed| {
            let mut game = Tetris::new(seed, 0);
            (0..14).map(|_| game.next_piece()).collect::<Vec<_>>()
        };
        assert_eq!(deal(7), deal(7));
        assert_ne!(deal(7), deal(8));
    }

    #[test]
    fn pieces_appear_centered_at_the_top() {
        let game = game_with(Piece::T, &[]);
        assert_eq!(
            sorted(game.piece_cells()),
            sorted([(-1, 4), (0, 3), (0, 4), (0, 5)])
        );
        let game = game_with(Piece::I, &[]);
        assert_eq!(
            sorted(game.piece_cells()),
            sorted([(0, 3), (0, 4), (0, 5), (0, 6)])
        );
        let game = game_with(Piece::O, &[]);
        assert_eq!(
            sorted(game.piece_cells()),
            sorted([(-1, 4), (-1, 5), (0, 4), (0, 5)])
        );
    }

    #[test]
    fn walls_stop_pieces() {
        let mut game = game_with(Piece::O, &[]);
        for _ in 0..4 {
            assert!(game.act(Action::Left));
        }
        assert!(!game.act(Action::Left));
        assert!(game.piece_cells().iter().any(|&(_, c)| c == 0));
        for _ in 0..8 {
            assert!(game.act(Action::Right));
        }
        assert!(!game.act(Action::Right));
        assert!(
            game.piece_cells()
                .iter()
                .any(|&(_, c)| c == WIDTH as i32 - 1)
        );
    }

    #[test]
    fn nothing_falls_before_the_game_starts() {
        let mut game = Tetris::new(1, 0);
        let before = game.piece_cells();
        game.tick(10_000);
        assert_eq!(game.piece_cells(), before);
        assert!(game.can_switch_theme());
        game.act(Action::Left);
        assert!(game.started());
        assert!(!game.can_switch_theme());
    }

    #[test]
    fn themes_unlock_only_when_they_can_be_switched() {
        let fusion = crate::tree::node_index("fusion").unwrap();
        let rich = || {
            let mut unlocks = Unlocks::new();
            unlocks.earn(1000);
            unlocks
        };
        let mut game = Tetris::new(1, 0);
        assert!(game.can_unlock()); // before the game starts
        assert!(game.unlock(&mut rich(), fusion));
        game.start();
        assert!(!game.can_unlock()); // mid-game
        let mut unlocks = rich();
        assert!(!game.unlock(&mut unlocks, fusion));
        assert_eq!(unlocks.dust(), 1000);
        assert!(game.set_paused(true));
        assert!(!game.can_unlock(), "pausing doesn't end the game");

        let mut over = game_with(Piece::O, &[]);
        over.well[1] = [1, 1, 1, 1, 1, 1, 1, 1, 1, 0];
        over.spawn(Piece::T);
        assert!(over.over());
        assert!(over.unlock(&mut rich(), fusion));

        let mut won = game_with(Piece::I, &["###....###"]);
        won.lines = (WIN_LEVEL - 1) * LINES_PER_LEVEL - 1;
        won.act(Action::HardDrop);
        assert!(won.showing_win());
        assert!(won.unlock(&mut rich(), fusion));
        won.continue_playing();
        assert!(!won.unlock(&mut rich(), fusion));
    }

    #[test]
    fn gravity_drops_a_row_per_interval() {
        let mut game = game_with(Piece::T, &[]);
        let row = |game: &Tetris| game.piece_cells().iter().map(|&(r, _)| r).max();
        assert_eq!(row(&game), Some(0));
        game.tick(999);
        assert_eq!(row(&game), Some(0));
        game.tick(1);
        assert_eq!(row(&game), Some(1));
        game.tick(2500);
        assert_eq!(row(&game), Some(3));
    }

    #[test]
    fn speed_is_capped() {
        assert_eq!(gravity_ms(1), 1000);
        assert!(gravity_ms(2) < gravity_ms(1));
        assert_eq!(gravity_ms(20), gravity_ms(MAX_GRAVITY_LEVEL));
        assert!(gravity_ms(MAX_GRAVITY_LEVEL) >= 100);
    }

    #[test]
    fn soft_drop_moves_down_for_a_point() {
        let mut game = game_with(Piece::T, &[]);
        assert!(game.act(Action::SoftDrop));
        assert_eq!(game.score, 1);
        assert_eq!(game.piece_cells().iter().map(|&(r, _)| r).max(), Some(1));
    }

    #[test]
    fn hard_drop_lands_locks_and_scores() {
        let mut game = game_with(Piece::O, &[]);
        let next = game.preview().next().unwrap();
        assert!(game.act(Action::HardDrop));
        // The O's bottom fell from visible row 0 to row 19.
        assert_eq!(game.score, 2 * (HEIGHT as u32 - 1));
        assert_eq!(game.cell(19, 4), Some(Piece::O));
        assert_eq!(game.cell(18, 5), Some(Piece::O));
        assert_eq!(game.locks(), 1);
        assert_eq!(game.piece(), next);
    }

    #[test]
    fn the_ghost_shows_where_the_piece_lands() {
        let game = game_with(Piece::O, &["##########"]);
        assert_eq!(
            sorted(game.ghost_cells()),
            sorted([(17, 4), (17, 5), (18, 4), (18, 5)])
        );
    }

    #[test]
    fn full_rows_clear_and_score_by_level() {
        let mut game = game_with(Piece::I, &["###....###"]);
        game.act(Action::HardDrop);
        assert_eq!(game.lines, 1);
        assert_eq!(game.cleared(), &[19]);
        assert_eq!(game.score, 2 * 19 + 100);
        assert!((0..WIDTH).all(|c| game.cell(19, c).is_none()));

        let mut game = game_with(Piece::I, &["#########."; 4]);
        game.act(Action::RotateClockwise);
        while game.act(Action::Right) {}
        game.score = 0;
        game.lines = 10; // level 2
        game.act(Action::HardDrop);
        assert_eq!(game.lines, 14);
        assert_eq!(game.cleared(), &[16, 17, 18, 19]);
        // The standing I fell 17 rows.
        assert_eq!(game.score, 2 * 17 + 800 * 2);
    }

    #[test]
    fn rows_above_a_clear_move_down() {
        let mut game = game_with(Piece::I, &["#.........", "###....###"]);
        game.act(Action::HardDrop);
        assert_eq!(game.cell(19, 0), Some(Piece::I));
        assert!((1..WIDTH).all(|c| game.cell(19, c).is_none()));
    }

    #[test]
    fn levels_climb_every_ten_lines() {
        let mut game = Tetris::new(1, 0);
        assert_eq!(game.level(), 1);
        game.lines = 9;
        assert_eq!(game.level(), 1);
        game.lines = 10;
        assert_eq!(game.level(), 2);
        game.lines = 500;
        assert_eq!(level_tier(game.level()), MAX_RANK as usize - 1);
        assert_eq!(level_tier(1), 0);
    }

    #[test]
    fn resting_pieces_lock_after_the_delay() {
        let mut game = game_with(Piece::O, &[]);
        while game.act(Action::SoftDrop) {}
        game.tick(LOCK_DELAY_MS - 1);
        assert_eq!(game.locks(), 0);
        game.tick(1);
        assert_eq!(game.locks(), 1);
    }

    #[test]
    fn moving_a_resting_piece_restarts_its_delay_a_limited_number_of_times() {
        let mut game = game_with(Piece::T, &[]);
        while game.act(Action::SoftDrop) {}
        for i in 0..MAX_LOCK_RESETS {
            game.tick(LOCK_DELAY_MS - 1);
            let direction = if i % 2 == 0 {
                Action::Left
            } else {
                Action::Right
            };
            assert!(game.act(direction));
            assert_eq!(game.locks(), 0);
        }
        // The resets are used up, so moving no longer helps.
        game.tick(LOCK_DELAY_MS - 1);
        game.act(Action::Left);
        game.tick(1);
        assert_eq!(game.locks(), 1);
    }

    #[test]
    fn rotation_kicks_off_walls() {
        // A vertical I against the left wall can still turn flat.
        let mut game = game_with(Piece::I, &[]);
        game.act(Action::RotateClockwise);
        while game.act(Action::Left) {}
        assert!(game.act(Action::RotateClockwise));
        assert!(game.piece_cells().iter().all(|&(_, c)| c >= 0));
        // A T against the right wall turns too.
        let mut game = game_with(Piece::T, &[]);
        game.act(Action::RotateCounterclockwise);
        while game.act(Action::Right) {}
        assert!(game.act(Action::RotateCounterclockwise));
        assert!(game.piece_cells().iter().all(|&(_, c)| c < WIDTH as i32));
    }

    #[test]
    fn rotating_both_ways_returns_to_the_start() {
        for piece in Piece::ALL {
            let mut game = game_with(piece, &[]);
            game.act(Action::SoftDrop);
            game.act(Action::SoftDrop);
            let before = sorted(game.piece_cells());
            game.act(Action::RotateClockwise);
            game.act(Action::RotateCounterclockwise);
            assert_eq!(sorted(game.piece_cells()), before, "{piece:?}");
        }
    }

    #[test]
    fn hold_swaps_once_per_piece() {
        let mut game = game_with(Piece::T, &[]);
        let next = game.preview().next().unwrap();
        assert!(game.act(Action::Hold));
        assert_eq!(game.held(), Some(Piece::T));
        assert_eq!(game.piece(), next);
        assert!(!game.act(Action::Hold));
        game.act(Action::HardDrop);
        assert!(game.act(Action::Hold));
        assert_eq!(game.piece(), Piece::T);
    }

    #[test]
    fn the_game_ends_when_a_piece_cannot_appear() {
        let mut game = game_with(Piece::O, &[]);
        // Stack up into the hidden rows where pieces appear.
        game.well[1] = [1, 1, 1, 1, 1, 1, 1, 1, 1, 0];
        game.spawn(Piece::T);
        assert!(game.over());
        assert!(!game.act(Action::Left));
        game.tick(5000);
        assert!(game.can_switch_theme());
    }

    #[test]
    fn the_game_ends_when_a_piece_locks_above_the_well() {
        let mut game = game_with(Piece::O, &[]);
        // The top visible row is filled under the O, but not full, so it won't clear.
        game.well[HIDDEN] = [0, 1, 1, 1, 1, 1, 1, 1, 1, 1];
        game.spawn(Piece::O);
        assert!(game.piece_cells().iter().all(|&(r, _)| r < 0));
        game.act(Action::HardDrop);
        assert!(game.over());
    }

    #[test]
    fn reaching_the_top_level_wins_and_pauses_play() {
        let mut game = game_with(Piece::I, &["###....###"]);
        game.lines = (WIN_LEVEL - 1) * LINES_PER_LEVEL - 1;
        game.act(Action::HardDrop);
        assert!(game.won);
        assert!(game.showing_win());
        assert!(game.can_switch_theme());
        let before = game.piece_cells();
        game.tick(5000);
        assert_eq!(game.piece_cells(), before);
        assert!(!game.act(Action::Left));
        game.continue_playing();
        assert!(!game.showing_win());
        assert!(game.act(Action::Left));
    }

    #[test]
    fn pausing_stops_play() {
        let mut game = Tetris::new(1, 0);
        assert!(!game.set_paused(true), "nothing to pause before starting");
        game.start();
        assert!(game.set_paused(true));
        let before = game.piece_cells();
        game.tick(5000);
        assert!(!game.act(Action::Left));
        assert_eq!(game.piece_cells(), before);
        assert!(!game.can_switch_theme());
        assert!(game.set_paused(false));
        game.tick(1000);
        assert_ne!(game.piece_cells(), before);
    }

    #[test]
    fn reset_keeps_best_and_theme() {
        let mut game = game_with(Piece::O, &[]);
        game.set_theme(3);
        game.act(Action::HardDrop);
        let best = game.best;
        assert!(best > 0);
        game.reset();
        assert_eq!(
            (game.score, game.lines, game.best, game.theme),
            (0, 0, best, 3)
        );
        assert!(!game.started());
        assert!((0..HEIGHT).all(|r| (0..WIDTH).all(|c| game.cell(r, c).is_none())));
    }

    #[test]
    fn its_id_is_not_a_board_id() {
        assert!(MODES.iter().all(|mode| mode.id != ID));
    }

    /// xterm-256 color as RGB.
    fn xterm_rgb(n: u8) -> (i32, i32, i32) {
        const STEPS: [i32; 6] = [0, 95, 135, 175, 215, 255];
        match n {
            0..16 => panic!("themes use only the 6x6x6 cube and the grays"),
            232.. => {
                let v = 8 + 10 * (n as i32 - 232);
                (v, v, v)
            }
            _ => {
                let i = n as usize - 16;
                (STEPS[i / 36], STEPS[i / 6 % 6], STEPS[i % 6])
            }
        }
    }

    #[test]
    fn only_themes_with_twelve_tiers_fit() {
        for theme in &THEMES {
            assert_eq!(theme_fits(theme), theme.tiers.len() == 12, "{}", theme.id);
        }
        assert!(!theme_fits(&THEMES[crate::theme_index("syntax").unwrap()]));
        static TIERS: [crate::Tier; 11] = [
            crate::tier("A", 'A', 1, 0),
            crate::tier("B", 'B', 2, 0),
            crate::tier("C", 'C', 3, 0),
            crate::tier("D", 'D', 4, 0),
            crate::tier("E", 'E', 5, 0),
            crate::tier("F", 'F', 6, 0),
            crate::tier("G", 'G', 7, 0),
            crate::tier("H", 'H', 8, 0),
            crate::tier("I", 'I', 9, 0),
            crate::tier("J", 'J', 10, 0),
            crate::tier("K", 'K', 11, 0),
        ];
        let eleven = Theme {
            id: "eleven",
            name: "Eleven",
            win_message: "You made a K!",
            extra_tier: None,
            tiers: &TIERS,
            facts: &["a", "b", "c", "d", "e", "f", "g", "h", "i", "j", "k"],
        };
        assert!(!theme_fits(&eleven));
        let mut game = Tetris::new(1, 0);
        game.set_theme(THEMES.len());
        assert_eq!(game.theme, 0);
    }

    #[test]
    fn pieces_have_clearly_different_colors_in_every_theme() {
        // Themes that don't fit are never played in Tetris.
        for theme in THEMES.iter().filter(|theme| theme_fits(theme)) {
            for (i, a) in Piece::ALL.iter().enumerate() {
                assert!(
                    a.tier() < MAX_RANK as usize - 1,
                    "the top tier is the prize"
                );
                for b in &Piece::ALL[i + 1..] {
                    let (ra, ga, ba) = xterm_rgb(theme.tiers[a.tier()].bg);
                    let (rb, gb, bb) = xterm_rgb(theme.tiers[b.tier()].bg);
                    let distance = ((ra - rb).pow(2) + (ga - gb).pow(2) + (ba - bb).pow(2)) as f64;
                    // At least one full step of the color cube apart.
                    assert!(
                        distance.sqrt() >= 40.0,
                        "{}: {a:?} and {b:?} look alike",
                        theme.id
                    );
                }
            }
        }
    }
}
