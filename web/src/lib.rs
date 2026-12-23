//! WebAssembly exports for the page. `web/www/app.js` is the other side
//! of this interface, so change the two together.
//!
//! These are plain exported functions rather than wasm-bindgen bindings, so
//! the page can load the module with no generated code or extra dependency.

#[cfg(test)]
mod colors;
mod labels;
mod sprites;

use std::sync::Mutex;

use sprites::Sprite;
use stardust_core::tetris::{self, Action, Piece, Tetris};
use stardust_core::tree::{self, TREE, Unlocks, dust_for_move};
use stardust_core::{Cell, Direction, Game, MAX_RANK, MAX_SIZE, MODES, Slide, THEMES};

/// The mode index the page uses for Tetris: one past the merge game's modes.
const TETRIS_MODE: usize = MODES.len();

struct Session {
    game: Game,
    tetris: Tetris,
    /// Tetris is the current mode, so the shared exports describe it.
    playing_tetris: bool,
    unlocks: Unlocks,
    slides: Vec<Slide>,
    spawned: Vec<Cell>,
}

impl Session {
    fn new(seed: u32, best: u32) -> Self {
        Session {
            game: Game::new(seed as u64, best),
            tetris: Tetris::new(seed as u64, 0),
            playing_tetris: false,
            unlocks: Unlocks::new(),
            slides: Vec::new(),
            spawned: Vec::new(),
        }
    }

    /// Whether a theme can be played in the current mode.
    fn theme_fits(&self, index: usize) -> bool {
        if self.playing_tetris {
            THEMES.get(index).is_some_and(tetris::theme_fits)
        } else {
            self.game.theme_fits(index)
        }
    }

    /// Whether a theme can be chosen in the current mode: it fits and it's
    /// unlocked in the theme tree. For the merge game this is
    /// `Game::theme_available`; Tetris has its own fit.
    fn theme_available(&self, index: usize) -> bool {
        if self.playing_tetris {
            self.theme_fits(index)
                && THEMES
                    .get(index)
                    .is_some_and(|theme| self.unlocks.theme_unlocked(theme.id))
        } else {
            self.game.theme_available(index, &self.unlocks)
        }
    }

    fn can_switch_theme(&self) -> bool {
        if self.playing_tetris {
            self.tetris.can_switch_theme()
        } else {
            self.game.can_switch_theme()
        }
    }

    /// Whether the current game allows unlocking themes now.
    fn can_unlock(&self) -> bool {
        if self.playing_tetris {
            self.tetris.can_unlock()
        } else {
            self.game.can_unlock()
        }
    }

    /// Unlocks a node if the current game allows it now. See `Game::unlock`.
    fn unlock(&mut self, node: usize) -> bool {
        if self.playing_tetris {
            self.tetris.unlock(&mut self.unlocks, node)
        } else {
            self.game.unlock(&mut self.unlocks, node)
        }
    }

    /// The current mode's top rank, which picks the tiers its tier list shows.
    /// Tetris climbs all of them.
    fn top_rank(&self) -> u8 {
        if self.playing_tetris {
            MAX_RANK
        } else {
            self.game.mode().top_rank
        }
    }

    /// Replaces the running game with a saved one. Returns false and changes
    /// nothing if the saved state is impossible. The random generator keeps
    /// its fresh seed. The best score is raised to at least the saved score.
    fn restore(
        &mut self,
        saved: &Staging,
        score: u32,
        won: bool,
        continued: bool,
        moves: u32,
    ) -> bool {
        if self.playing_tetris {
            return false;
        }
        let mode = self.game.mode();
        let cells = mode.size * mode.size;
        let all_set = saved.size == mode.size && saved.filled == (1 << cells) - 1;
        let empty = saved.cells.iter().all(|&rank| rank == 0);
        let blocked = saved.blocked.iter().filter(|&&b| b).count();
        let too_high = saved.cells.iter().any(|&rank| rank > mode.top_rank);
        // Scoring, winning and continuing all take at least one move.
        let no_moves_yet = moves == 0 && (score > 0 || won);
        if saved.bad
            || !all_set
            || empty
            || blocked != mode.blocked
            || too_high
            || (continued && !won)
            || no_moves_yet
        {
            return false;
        }
        let mut board = stardust_core::Board::new(mode.size);
        for i in 0..cells {
            let cell = (i / mode.size, i % mode.size);
            if saved.blocked[i] {
                board.block(cell);
            } else {
                board[cell.0][cell.1] = saved.cells[i];
            }
        }
        self.game.board = board;
        self.game.score = score;
        self.game.best = self.game.best.max(score);
        self.game.won = won;
        self.game.continued = continued;
        self.game.moves = moves;
        self.slides.clear();
        self.spawned.clear();
        true
    }

    fn try_move(&mut self, direction: Direction) -> bool {
        self.slides.clear();
        self.spawned.clear();
        if self.playing_tetris || self.game.showing_win() || self.game.over() {
            return false;
        }
        let Some((result, spawned)) = self.game.try_move(direction) else {
            return false;
        };
        self.unlocks.earn(dust_for_move(&result));
        self.slides = result.slides;
        self.spawned = spawned;
        true
    }
}

fn direction(code: u32) -> Option<Direction> {
    match code {
        0 => Some(Direction::Up),
        1 => Some(Direction::Down),
        2 => Some(Direction::Left),
        3 => Some(Direction::Right),
        _ => None,
    }
}

/// Bits, lowest first: from row, from column, to row, to column (4 each), rank.
fn pack_slide(slide: &Slide) -> u32 {
    slide.from.0 as u32
        | (slide.from.1 as u32) << 4
        | (slide.to.0 as u32) << 8
        | (slide.to.1 as u32) << 12
        | (slide.rank as u32) << 16
}

/// Bits, lowest first: row, column (4 each).
fn pack_cell((r, c): Cell) -> u32 {
    r as u32 | (c as u32) << 4
}

/// A saved board being loaded cell by cell, checked before it is applied.
struct Staging {
    /// Cells along each side of the board being loaded.
    size: usize,
    /// Ranks, row by row. Blocked cells hold 0.
    cells: [u8; MAX_SIZE * MAX_SIZE],
    blocked: [bool; MAX_SIZE * MAX_SIZE],
    /// One bit per cell that has been loaded, as a rank or as blocked.
    filled: u64,
    /// A cell was out of range or loaded twice, so the whole load is rejected.
    bad: bool,
}

impl Staging {
    const fn new(size: usize) -> Self {
        Staging {
            size,
            cells: [0; MAX_SIZE * MAX_SIZE],
            blocked: [false; MAX_SIZE * MAX_SIZE],
            filled: 0,
            bad: false,
        }
    }

    /// Marks a cell loaded. Returns false, and spoils the load, if it can't be.
    fn fill(&mut self, index: u32, valid: bool) -> bool {
        let index = index as usize;
        if !valid || index >= self.size * self.size || self.filled & 1 << index != 0 {
            self.bad = true;
            return false;
        }
        self.filled |= 1 << index;
        true
    }

    fn set(&mut self, index: u32, rank: u32) -> bool {
        let ok = self.fill(index, rank <= MAX_RANK as u32);
        if ok {
            self.cells[index as usize] = rank as u8;
        }
        ok
    }

    fn block(&mut self, index: u32) -> bool {
        let ok = self.fill(index, true);
        if ok {
            self.blocked[index as usize] = true;
        }
        ok
    }
}

static STAGING: Mutex<Staging> = Mutex::new(Staging::new(0));

static SESSION: Mutex<Option<Session>> = Mutex::new(None);

/// Runs `action` on the session, or returns the default before `stardust_init`.
fn with_session<T: Default>(action: impl FnOnce(&mut Session) -> T) -> T {
    let mut session = SESSION.lock().unwrap();
    session.as_mut().map(action).unwrap_or_default()
}

/// Starts the first game. Must be called before anything else.
#[unsafe(no_mangle)]
pub extern "C" fn stardust_init(seed: u32, best: u32) {
    *SESSION.lock().unwrap() = Some(Session::new(seed, best));
}

/// Starts a new game, keeping the best score.
#[unsafe(no_mangle)]
pub extern "C" fn stardust_new_game() {
    with_session(|session| {
        if session.playing_tetris {
            session.tetris.reset();
        } else {
            session.game.reset();
        }
        session.slides.clear();
        session.spawned.clear();
    });
}

/// Directions: 0 up, 1 down, 2 left, 3 right. Returns 1 if the tiles moved.
#[unsafe(no_mangle)]
pub extern "C" fn stardust_try_move(code: u32) -> u32 {
    with_session(|session| direction(code).is_some_and(|d| session.try_move(d)) as u32)
}

/// Dismisses the win message so play can continue.
#[unsafe(no_mangle)]
pub extern "C" fn stardust_continue() {
    with_session(|session| {
        if session.playing_tetris {
            session.tetris.continue_playing();
        } else if session.game.showing_win() {
            session.game.continued = true;
        }
    });
}

/// Starts loading a saved game on the current mode, so choose the saved
/// game's mode first. Follow with `stardust_restore_cell` or
/// `stardust_restore_block` for every cell (index is row * size + column), then
/// `stardust_restore_commit`.
#[unsafe(no_mangle)]
pub extern "C" fn stardust_restore_begin() {
    let size = with_session(|session| session.game.mode().size);
    *STAGING.lock().unwrap() = Staging::new(size);
}

/// Stages one cell's rank, 0 if empty. Returns 0 if the index or rank is out
/// of range, or the cell was already staged.
#[unsafe(no_mangle)]
pub extern "C" fn stardust_restore_cell(index: u32, rank: u32) -> u32 {
    STAGING.lock().unwrap().set(index, rank) as u32
}

/// Stages one blocked cell. Returns 0 if the index is out of range or the cell
/// was already staged.
#[unsafe(no_mangle)]
pub extern "C" fn stardust_restore_block(index: u32) -> u32 {
    STAGING.lock().unwrap().block(index) as u32
}

/// Applies the staged game if it is valid and returns 1. Otherwise returns 0
/// and the running game is untouched. `won` and `continued` are 0 or 1, and
/// `moves` is how many moves the game has had.
#[unsafe(no_mangle)]
pub extern "C" fn stardust_restore_commit(score: u32, won: u32, continued: u32, moves: u32) -> u32 {
    let staged = std::mem::replace(&mut *STAGING.lock().unwrap(), Staging::new(0));
    if won > 1 || continued > 1 {
        return 0;
    }
    with_session(|session| session.restore(&staged, score, won == 1, continued == 1, moves) as u32)
}

/// Cells along each side of the current board.
#[unsafe(no_mangle)]
pub extern "C" fn stardust_size() -> u32 {
    with_session(|session| session.game.board.size() as u32)
}

/// The rank at a cell, or 0 if it's empty, blocked or off the board.
#[unsafe(no_mangle)]
pub extern "C" fn stardust_cell(r: u32, c: u32) -> u32 {
    with_session(|session| {
        let (r, c) = (r as usize, c as usize);
        let size = session.game.board.size();
        if r < size && c < size {
            session.game.board[r][c] as u32
        } else {
            0
        }
    })
}

/// Whether a cell is blocked: it never holds a tile and stops slides.
#[unsafe(no_mangle)]
pub extern "C" fn stardust_blocked(r: u32, c: u32) -> u32 {
    with_session(|session| {
        let (r, c) = (r as usize, c as usize);
        let size = session.game.board.size();
        (r < size && c < size && session.game.board.is_blocked((r, c))) as u32
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn stardust_score() -> u32 {
    with_session(|session| {
        if session.playing_tetris {
            session.tetris.score
        } else {
            session.game.score
        }
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn stardust_best() -> u32 {
    with_session(|session| {
        if session.playing_tetris {
            session.tetris.best
        } else {
            session.game.best
        }
    })
}

/// Raises the current mode's best score, as when a cloud save has a higher
/// one. Never lowers it, and leaves the game in progress alone.
#[unsafe(no_mangle)]
pub extern "C" fn stardust_raise_best(best: u32) {
    with_session(|session| {
        let current = if session.playing_tetris {
            &mut session.tetris.best
        } else {
            &mut session.game.best
        };
        *current = best.max(*current);
    })
}

/// Whether the top tile (or in Tetris, the top level) has been reached, even
/// if the message was dismissed.
#[unsafe(no_mangle)]
pub extern "C" fn stardust_won() -> u32 {
    with_session(|session| {
        if session.playing_tetris {
            session.tetris.won as u32
        } else {
            session.game.won as u32
        }
    })
}

/// Whether the player dismissed the win message and kept playing.
#[unsafe(no_mangle)]
pub extern "C" fn stardust_continued() -> u32 {
    with_session(|session| {
        if session.playing_tetris {
            session.tetris.continued as u32
        } else {
            session.game.continued as u32
        }
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn stardust_showing_win() -> u32 {
    with_session(|session| {
        if session.playing_tetris {
            session.tetris.showing_win() as u32
        } else {
            session.game.showing_win() as u32
        }
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn stardust_over() -> u32 {
    with_session(|session| {
        if session.playing_tetris {
            session.tetris.over() as u32
        } else {
            session.game.over() as u32
        }
    })
}

/// How many tiles the last move slid. See `pack_slide`.
#[unsafe(no_mangle)]
pub extern "C" fn stardust_slide_count() -> u32 {
    with_session(|session| session.slides.len() as u32)
}

#[unsafe(no_mangle)]
pub extern "C" fn stardust_slide(index: u32) -> u32 {
    with_session(|session| session.slides.get(index as usize).map_or(0, pack_slide))
}

/// How many tiles the last move spawned.
#[unsafe(no_mangle)]
pub extern "C" fn stardust_spawn_count() -> u32 {
    with_session(|session| session.spawned.len() as u32)
}

/// The cell of a tile the last move spawned (see `pack_cell`), or -1 if the
/// index is out of range.
#[unsafe(no_mangle)]
pub extern "C" fn stardust_spawned(index: u32) -> i32 {
    with_session(|session| {
        session
            .spawned
            .get(index as usize)
            .map_or(-1, |&cell| pack_cell(cell) as i32)
    })
}

/// How many moves the current game has had. In Tetris, how many pieces have
/// locked.
#[unsafe(no_mangle)]
pub extern "C" fn stardust_moves() -> u32 {
    with_session(|session| {
        if session.playing_tetris {
            session.tetris.locks()
        } else {
            session.game.moves
        }
    })
}

/// How many modes there are: the merge game's boards, then Tetris.
#[unsafe(no_mangle)]
pub extern "C" fn stardust_mode_count() -> u32 {
    TETRIS_MODE as u32 + 1
}

/// The current mode's index.
#[unsafe(no_mangle)]
pub extern "C" fn stardust_mode() -> u32 {
    with_session(|session| stardust_mode_of(session) as u32)
}

/// Chooses a mode by index, starting a new game on it with `best` as its best
/// score. Returns 1 if it is now the current mode, and 0 if the index is out
/// of range or switching isn't allowed. Choosing the current mode changes
/// nothing. Modes can change when themes can. The theme carries over, unless
/// it doesn't fit the new mode: then it falls back to the default, so read
/// `stardust_theme` again after.
#[unsafe(no_mangle)]
pub extern "C" fn stardust_set_mode(index: u32, best: u32) -> u32 {
    with_session(|session| {
        let index = index as usize;
        let current = stardust_mode_of(session);
        if index > TETRIS_MODE {
            return 0;
        }
        if index == current {
            return 1;
        }
        if !session.can_switch_theme() {
            return 0;
        }
        if index == TETRIS_MODE {
            session.tetris.theme = 0;
            session.tetris.set_theme(session.game.theme);
            session.tetris.best = best;
            session.tetris.reset();
            session.playing_tetris = true;
        } else {
            if session.playing_tetris {
                session.game.theme = session.tetris.theme;
                session.playing_tetris = false;
            }
            // Always a new game, even on the board played before Tetris.
            session.game.set_mode(&MODES[index], best);
        }
        session.slides.clear();
        session.spawned.clear();
        1
    })
}

fn stardust_mode_of(session: &Session) -> usize {
    if session.playing_tetris {
        TETRIS_MODE
    } else {
        let mode = session.game.mode();
        MODES.iter().position(|m| m == mode).unwrap_or(0)
    }
}

/// Whether the mode may be changed now, which is when the theme may.
#[unsafe(no_mangle)]
pub extern "C" fn stardust_can_switch_mode() -> u32 {
    with_session(|session| session.can_switch_theme() as u32)
}

/// Where a mode's UTF-8 id is stored in the module's memory.
#[unsafe(no_mangle)]
pub extern "C" fn stardust_mode_id_ptr(mode: u32) -> *const u8 {
    mode_text(mode, |m| m.id, tetris::ID).map_or(std::ptr::null(), str::as_ptr)
}

#[unsafe(no_mangle)]
pub extern "C" fn stardust_mode_id_len(mode: u32) -> u32 {
    mode_text(mode, |m| m.id, tetris::ID).map_or(0, |t| t.len() as u32)
}

/// Where a mode's UTF-8 display name is stored.
#[unsafe(no_mangle)]
pub extern "C" fn stardust_mode_name_ptr(mode: u32) -> *const u8 {
    mode_text(mode, |m| m.name, tetris::NAME).map_or(std::ptr::null(), str::as_ptr)
}

#[unsafe(no_mangle)]
pub extern "C" fn stardust_mode_name_len(mode: u32) -> u32 {
    mode_text(mode, |m| m.name, tetris::NAME).map_or(0, |t| t.len() as u32)
}

/// Some text about a merge mode, or `tetris` for the Tetris mode.
fn mode_text(
    mode: u32,
    text: impl Fn(&stardust_core::Mode) -> &'static str,
    tetris: &'static str,
) -> Option<&'static str> {
    match mode as usize {
        TETRIS_MODE => Some(tetris),
        index => MODES.get(index).map(text),
    }
}

/// A mode's rules. Bits, lowest first: size, blocked cells, spawns per move,
/// top rank (8 each). Tetris has only a top rank, since it climbs every tier.
#[unsafe(no_mangle)]
pub extern "C" fn stardust_mode_rules(mode: u32) -> u32 {
    if mode as usize == TETRIS_MODE {
        return (MAX_RANK as u32) << 24;
    }
    MODES.get(mode as usize).map_or(0, |m| {
        m.size as u32
            | (m.blocked as u32) << 8
            | (m.spawns as u32) << 16
            | (m.top_rank as u32) << 24
    })
}

/// How many themes there are.
#[unsafe(no_mangle)]
pub extern "C" fn stardust_theme_count() -> u32 {
    THEMES.len() as u32
}

/// The current theme's index.
#[unsafe(no_mangle)]
pub extern "C" fn stardust_theme() -> u32 {
    with_session(|session| {
        if session.playing_tetris {
            session.tetris.theme as u32
        } else {
            session.game.theme as u32
        }
    })
}

/// Whether the theme may be changed now: before the first move, when the game
/// is over, or while the win message shows.
#[unsafe(no_mangle)]
pub extern "C" fn stardust_can_switch_theme() -> u32 {
    with_session(|session| session.can_switch_theme() as u32)
}

/// Whether a theme can be played on a mode's board, which needs tiers for its
/// top rank. 0 if either index is out of range.
#[unsafe(no_mangle)]
pub extern "C" fn stardust_theme_fits(theme: u32, mode: u32) -> u32 {
    match (THEMES.get(theme as usize), mode as usize) {
        (Some(theme), TETRIS_MODE) => tetris::theme_fits(theme) as u32,
        (Some(theme), mode) => MODES.get(mode).is_some_and(|m| theme.fits(m)) as u32,
        _ => 0,
    }
}

/// Whether a theme can be chosen in the current mode: it fits and it's
/// unlocked in the theme tree.
#[unsafe(no_mangle)]
pub extern "C" fn stardust_theme_available(index: u32) -> u32 {
    with_session(|session| session.theme_available(index as usize) as u32)
}

/// Chooses a theme by index. Returns 1 if it is now the current theme, and 0
/// if the index is out of range, the theme doesn't fit the current board or
/// is locked, or switching isn't allowed (unless it is already current). The
/// board and score never change.
#[unsafe(no_mangle)]
pub extern "C" fn stardust_set_theme(index: u32) -> u32 {
    with_session(|session| {
        let index = index as usize;
        if !session.theme_available(index) {
            return 0;
        }
        if index as u32 != stardust_theme_of(session) {
            if !session.can_switch_theme() {
                return 0;
            }
            session.game.set_theme(index);
            session.tetris.set_theme(index);
        }
        1
    })
}

/// Stardust the player has to spend. Moves earn it; see `dust_for_move`.
#[unsafe(no_mangle)]
pub extern "C" fn stardust_dust() -> u32 {
    with_session(|session| session.unlocks.dust())
}

/// Starts loading saved unlocks: only the root unlocked, with this much
/// stardust. Follow with `stardust_unlocks_restore` for each unlocked node.
/// Safe during a game, which it doesn't touch.
#[unsafe(no_mangle)]
pub extern "C" fn stardust_unlocks_begin(dust: u32) {
    with_session(|session| {
        session.unlocks = Unlocks::new();
        session.unlocks.earn(dust);
    });
}

/// Marks a saved node unlocked, spending nothing. Returns 0 if there's no such
/// node.
#[unsafe(no_mangle)]
pub extern "C" fn stardust_unlocks_restore(node: u32) -> u32 {
    with_session(|session| session.unlocks.restore(node as usize) as u32)
}

/// How many themes have left the tree, whose unlocks are refunded.
#[unsafe(no_mangle)]
pub extern "C" fn stardust_retired_count() -> u32 {
    tree::RETIRED.len() as u32
}

/// What a retired theme cost to unlock, or 0 if out of range.
#[unsafe(no_mangle)]
pub extern "C" fn stardust_retired_cost(retired: u32) -> u32 {
    tree::RETIRED
        .get(retired as usize)
        .map_or(0, |retired| retired.cost)
}

/// Where the UTF-8 theme id of a retired node is stored.
#[unsafe(no_mangle)]
pub extern "C" fn stardust_retired_id_ptr(retired: u32) -> *const u8 {
    tree::RETIRED
        .get(retired as usize)
        .map_or(std::ptr::null(), |r| r.theme.as_ptr())
}

#[unsafe(no_mangle)]
pub extern "C" fn stardust_retired_id_len(retired: u32) -> u32 {
    tree::RETIRED
        .get(retired as usize)
        .map_or(0, |r| r.theme.len() as u32)
}

/// How many nodes the theme tree has. Node 0 is the root.
#[unsafe(no_mangle)]
pub extern "C" fn stardust_node_count() -> u32 {
    TREE.len() as u32
}

/// The index of a node's theme, or -1 if there's no such node.
#[unsafe(no_mangle)]
pub extern "C" fn stardust_node_theme(node: u32) -> i32 {
    tree::theme_of(node as usize).map_or(-1, |theme| theme as i32)
}

/// Stardust it costs to unlock a node.
#[unsafe(no_mangle)]
pub extern "C" fn stardust_node_cost(node: u32) -> u32 {
    TREE.get(node as usize).map_or(0, |n| n.cost)
}

/// How many nodes must be unlocked before this one.
#[unsafe(no_mangle)]
pub extern "C" fn stardust_node_requirement_count(node: u32) -> u32 {
    tree::requirements(node as usize).count() as u32
}

/// The node index of one of a node's requirements, or -1 if out of range.
#[unsafe(no_mangle)]
pub extern "C" fn stardust_node_requirement(node: u32, index: u32) -> i32 {
    tree::requirements(node as usize)
        .nth(index as usize)
        .map_or(-1, |p| p as i32)
}

/// Where a node is drawn. Bits, lowest first: column, row (8 each). See
/// `tree::layout`.
#[unsafe(no_mangle)]
pub extern "C" fn stardust_node_place(node: u32) -> u32 {
    tree::layout()
        .get(node as usize)
        .map_or(0, |&(column, row)| column as u32 | (row as u32) << 8)
}

/// Where the UTF-8 name of a node's branch is stored.
#[unsafe(no_mangle)]
pub extern "C" fn stardust_node_branch_ptr(node: u32) -> *const u8 {
    TREE.get(node as usize)
        .map_or(std::ptr::null(), |n| n.branch.name().as_ptr())
}

#[unsafe(no_mangle)]
pub extern "C" fn stardust_node_branch_len(node: u32) -> u32 {
    TREE.get(node as usize)
        .map_or(0, |n| n.branch.name().len() as u32)
}

#[unsafe(no_mangle)]
pub extern "C" fn stardust_node_unlocked(node: u32) -> u32 {
    with_session(|session| session.unlocks.is_unlocked(node as usize) as u32)
}

/// Whether every node this one requires is unlocked.
#[unsafe(no_mangle)]
pub extern "C" fn stardust_node_available(node: u32) -> u32 {
    with_session(|session| session.unlocks.is_available(node as usize) as u32)
}

/// Whether the current game allows unlocking themes now: before the first
/// move, while the win message shows, or when the game is over.
#[unsafe(no_mangle)]
pub extern "C" fn stardust_can_unlock() -> u32 {
    with_session(|session| session.can_unlock() as u32)
}

/// Unlocks a node and spends its cost. Returns 1 if it was unlocked now, and 0
/// if it was already, isn't available yet, costs more than the stardust, or
/// the game doesn't allow unlocking now (see `stardust_can_unlock`).
#[unsafe(no_mangle)]
pub extern "C" fn stardust_unlock(node: u32) -> u32 {
    with_session(|session| session.unlock(node as usize) as u32)
}

fn stardust_theme_of(session: &Session) -> u32 {
    if session.playing_tetris {
        session.tetris.theme as u32
    } else {
        session.game.theme as u32
    }
}

/// Where a theme's UTF-8 id is stored in the module's memory.
#[unsafe(no_mangle)]
pub extern "C" fn stardust_theme_id_ptr(theme: u32) -> *const u8 {
    THEMES
        .get(theme as usize)
        .map_or(std::ptr::null(), |t| t.id.as_ptr())
}

#[unsafe(no_mangle)]
pub extern "C" fn stardust_theme_id_len(theme: u32) -> u32 {
    THEMES.get(theme as usize).map_or(0, |t| t.id.len() as u32)
}

/// Where a theme's UTF-8 display name is stored.
#[unsafe(no_mangle)]
pub extern "C" fn stardust_theme_name_ptr(theme: u32) -> *const u8 {
    THEMES
        .get(theme as usize)
        .map_or(std::ptr::null(), |t| t.name.as_ptr())
}

#[unsafe(no_mangle)]
pub extern "C" fn stardust_theme_name_len(theme: u32) -> u32 {
    THEMES
        .get(theme as usize)
        .map_or(0, |t| t.name.len() as u32)
}

/// Where a theme's UTF-8 win message is stored.
#[unsafe(no_mangle)]
pub extern "C" fn stardust_theme_win_ptr(theme: u32) -> *const u8 {
    THEMES
        .get(theme as usize)
        .map_or(std::ptr::null(), |t| t.win_message.as_ptr())
}

#[unsafe(no_mangle)]
pub extern "C" fn stardust_theme_win_len(theme: u32) -> u32 {
    THEMES
        .get(theme as usize)
        .map_or(0, |t| t.win_message.len() as u32)
}

/// How many tiers a theme has, 11 or 12, or 0 if it is out of range. A board
/// uses all of them or all but the theme's extra tier. See
/// `stardust_tier_index`.
#[unsafe(no_mangle)]
pub extern "C" fn stardust_tier_count(theme: u32) -> u32 {
    THEMES
        .get(theme as usize)
        .map_or(0, |t| t.tiers.len() as u32)
}

/// The tier index (as the other tier exports take) of a rank on the current
/// board, or -1 if the theme or rank is out of range or the theme doesn't fit
/// the board.
#[unsafe(no_mangle)]
pub extern "C" fn stardust_tier_index(theme: u32, rank: u32) -> i32 {
    with_session(|session| {
        let top_rank = session.top_rank();
        let fits = session.theme_fits(theme as usize);
        match THEMES.get(theme as usize) {
            Some(theme) if fits && (1..=top_rank as u32).contains(&rank) => {
                theme.tier_index(rank as u8, top_rank) as i32
            }
            _ => -1,
        }
    })
}

fn tier(theme: u32, tier: u32) -> Option<&'static stardust_core::Tier> {
    THEMES.get(theme as usize)?.tiers.get(tier as usize)
}

/// The glyph of a tier as a Unicode code point. Tier 0 has rank 1.
#[unsafe(no_mangle)]
pub extern "C" fn stardust_tier_glyph(theme: u32, tier_index: u32) -> u32 {
    tier(theme, tier_index).map_or(0, |t| t.glyph as u32)
}

/// Where a tier's UTF-8 name is stored in the module's memory.
#[unsafe(no_mangle)]
pub extern "C" fn stardust_tier_name_ptr(theme: u32, tier_index: u32) -> *const u8 {
    tier(theme, tier_index).map_or(std::ptr::null(), |t| t.name.as_ptr())
}

#[unsafe(no_mangle)]
pub extern "C" fn stardust_tier_name_len(theme: u32, tier_index: u32) -> u32 {
    tier(theme, tier_index).map_or(0, |t| t.name.len() as u32)
}

/// Where a tier's whole UTF-8 name is stored, such as "Schopenhauer" where the
/// short name is "Schopen.". It's the same as the short name for most tiers.
#[unsafe(no_mangle)]
pub extern "C" fn stardust_tier_full_name_ptr(theme: u32, tier_index: u32) -> *const u8 {
    tier(theme, tier_index).map_or(std::ptr::null(), |t| t.full_name.as_ptr())
}

#[unsafe(no_mangle)]
pub extern "C" fn stardust_tier_full_name_len(theme: u32, tier_index: u32) -> u32 {
    tier(theme, tier_index).map_or(0, |t| t.full_name.len() as u32)
}

fn fact(theme: u32, tier_index: u32) -> Option<&'static str> {
    THEMES
        .get(theme as usize)?
        .facts
        .get(tier_index as usize)
        .copied()
}

/// Where a tier's UTF-8 fact is stored in the module's memory. Its length is 0
/// when the theme has no fact for that tier yet.
#[unsafe(no_mangle)]
pub extern "C" fn stardust_tier_fact_ptr(theme: u32, tier_index: u32) -> *const u8 {
    fact(theme, tier_index).map_or(std::ptr::null(), str::as_ptr)
}

#[unsafe(no_mangle)]
pub extern "C" fn stardust_tier_fact_len(theme: u32, tier_index: u32) -> u32 {
    fact(theme, tier_index).map_or(0, |f| f.len() as u32)
}

fn sprite(theme: u32, tier_index: u32) -> Option<&'static Sprite> {
    sprites::for_theme(THEMES.get(theme as usize)?.id)?.get(tier_index as usize)
}

#[unsafe(no_mangle)]
pub extern "C" fn stardust_sprite_width() -> u32 {
    sprites::WIDTH as u32
}

#[unsafe(no_mangle)]
pub extern "C" fn stardust_sprite_height() -> u32 {
    sprites::HEIGHT as u32
}

/// Whether a tier is drawn as a sprite rather than with its glyph.
#[unsafe(no_mangle)]
pub extern "C" fn stardust_tier_has_sprite(theme: u32, tier_index: u32) -> u32 {
    sprite(theme, tier_index).is_some() as u32
}

/// A sprite pixel. Bits, lowest first: blue, green, red (8 each), then 1 if the
/// pixel is opaque. Transparent and out-of-range pixels are 0.
#[unsafe(no_mangle)]
pub extern "C" fn stardust_tier_sprite_pixel(theme: u32, tier_index: u32, x: u32, y: u32) -> u32 {
    sprite(theme, tier_index)
        .and_then(|sprite| sprite.pixel(x as usize, y as usize))
        .map_or(0, |rgb| rgb | 1 << 24)
}

fn label(theme: u32, tier_index: u32) -> Option<&'static str> {
    labels::for_theme(THEMES.get(theme as usize)?.id)?
        .get(tier_index as usize)
        .copied()
}

/// Whether a tier is drawn as a short text label rather than with its glyph.
#[unsafe(no_mangle)]
pub extern "C" fn stardust_tier_has_label(theme: u32, tier_index: u32) -> u32 {
    label(theme, tier_index).is_some() as u32
}

/// Where a tier's UTF-8 label is stored in the module's memory.
#[unsafe(no_mangle)]
pub extern "C" fn stardust_tier_label_ptr(theme: u32, tier_index: u32) -> *const u8 {
    label(theme, tier_index).map_or(std::ptr::null(), str::as_ptr)
}

#[unsafe(no_mangle)]
pub extern "C" fn stardust_tier_label_len(theme: u32, tier_index: u32) -> u32 {
    label(theme, tier_index).map_or(0, |l| l.len() as u32)
}

// Tetris. These act on the Tetris game whether or not it is the current mode,
// but the page uses them only while it is. Pieces are numbered from 1 in
// `Piece::ALL` order (I, O, T, S, Z, J, L), with 0 for none.

fn piece_code(piece: Option<Piece>) -> u32 {
    piece.map_or(0, |p| p.index() as u32 + 1)
}

fn piece_from(code: u32) -> Option<Piece> {
    Piece::ALL.get((code as usize).checked_sub(1)?).copied()
}

/// Bits, lowest first: row + 4, column (8 each). The offset keeps rows above
/// the visible well, which are negative, packable.
fn pack_well_cell((r, c): (i32, i32)) -> u32 {
    (r + 4) as u32 | (c as u32) << 8
}

fn with_tetris<T: Default>(action: impl FnOnce(&mut Tetris) -> T) -> T {
    with_session(|session| action(&mut session.tetris))
}

/// Columns and visible rows in the well.
#[unsafe(no_mangle)]
pub extern "C" fn stardust_tetris_width() -> u32 {
    tetris::WIDTH as u32
}

#[unsafe(no_mangle)]
pub extern "C" fn stardust_tetris_height() -> u32 {
    tetris::HEIGHT as u32
}

/// Lets `ms` milliseconds of play pass, if the game is running.
#[unsafe(no_mangle)]
pub extern "C" fn stardust_tetris_tick(ms: u32) {
    with_tetris(|game| game.tick(ms));
}

/// Actions: 0 left, 1 right, 2 soft drop, 3 hard drop, 4 rotate clockwise, 5
/// rotate counterclockwise, 6 hold. Any action starts the game. Returns 1 if
/// anything changed.
#[unsafe(no_mangle)]
pub extern "C" fn stardust_tetris_act(code: u32) -> u32 {
    let action = match code {
        0 => Action::Left,
        1 => Action::Right,
        2 => Action::SoftDrop,
        3 => Action::HardDrop,
        4 => Action::RotateClockwise,
        5 => Action::RotateCounterclockwise,
        6 => Action::Hold,
        _ => return 0,
    };
    with_tetris(|game| game.act(action) as u32)
}

/// Whether pieces have begun to fall in this game.
#[unsafe(no_mangle)]
pub extern "C" fn stardust_tetris_started() -> u32 {
    with_tetris(|game| game.started() as u32)
}

#[unsafe(no_mangle)]
pub extern "C" fn stardust_tetris_paused() -> u32 {
    with_tetris(|game| game.paused() as u32)
}

/// Pauses (1) or resumes (0) a game in progress. Returns 1 if it changed.
#[unsafe(no_mangle)]
pub extern "C" fn stardust_tetris_set_paused(paused: u32) -> u32 {
    with_tetris(|game| game.set_paused(paused != 0) as u32)
}

#[unsafe(no_mangle)]
pub extern "C" fn stardust_tetris_level() -> u32 {
    with_tetris(|game| game.level())
}

#[unsafe(no_mangle)]
pub extern "C" fn stardust_tetris_lines() -> u32 {
    with_tetris(|game| game.lines)
}

/// The settled piece at a visible cell, or 0 if it's empty or off the well.
#[unsafe(no_mangle)]
pub extern "C" fn stardust_tetris_cell(r: u32, c: u32) -> u32 {
    with_tetris(|game| piece_code(game.cell(r as usize, c as usize)))
}

/// The falling piece.
#[unsafe(no_mangle)]
pub extern "C" fn stardust_tetris_piece() -> u32 {
    with_tetris(|game| piece_code(Some(game.piece())))
}

/// One of the falling piece's 4 cells (see `pack_well_cell`).
#[unsafe(no_mangle)]
pub extern "C" fn stardust_tetris_piece_cell(index: u32) -> u32 {
    with_tetris(|game| {
        game.piece_cells()
            .get(index as usize)
            .map_or(0, |&cell| pack_well_cell(cell))
    })
}

/// One of the 4 cells where the falling piece would land.
#[unsafe(no_mangle)]
pub extern "C" fn stardust_tetris_ghost_cell(index: u32) -> u32 {
    with_tetris(|game| {
        game.ghost_cells()
            .get(index as usize)
            .map_or(0, |&cell| pack_well_cell(cell))
    })
}

/// The held piece, or 0.
#[unsafe(no_mangle)]
pub extern "C" fn stardust_tetris_held() -> u32 {
    with_tetris(|game| piece_code(game.held()))
}

/// Whether the held piece can be swapped in now.
#[unsafe(no_mangle)]
pub extern "C" fn stardust_tetris_can_hold() -> u32 {
    with_tetris(|game| game.can_hold() as u32)
}

/// How many upcoming pieces the page shows.
#[unsafe(no_mangle)]
pub extern "C" fn stardust_tetris_preview_count() -> u32 {
    tetris::PREVIEW as u32
}

/// An upcoming piece, soonest first, or 0 past the preview.
#[unsafe(no_mangle)]
pub extern "C" fn stardust_tetris_preview(index: u32) -> u32 {
    with_tetris(|game| piece_code(game.preview().nth(index as usize)))
}

/// One of a piece's 4 cells in its starting orientation, for drawing it on
/// its own. Bits, lowest first: row, column (4 each).
#[unsafe(no_mangle)]
pub extern "C" fn stardust_tetris_shape_cell(piece: u32, index: u32) -> u32 {
    piece_from(piece)
        .and_then(|p| p.shape().get(index as usize).copied())
        .map_or(0, |(r, c)| r as u32 | (c as u32) << 4)
}

/// The tier index (as the tier exports take) a piece is drawn as, or -1.
#[unsafe(no_mangle)]
pub extern "C" fn stardust_tetris_piece_tier(piece: u32) -> i32 {
    piece_from(piece).map_or(-1, |p| p.tier() as i32)
}

/// The tier index a level stands for.
#[unsafe(no_mangle)]
pub extern "C" fn stardust_tetris_level_tier(level: u32) -> u32 {
    tetris::level_tier(level) as u32
}

/// Pieces locked in this game, which rises by one with each lock.
#[unsafe(no_mangle)]
pub extern "C" fn stardust_tetris_locks() -> u32 {
    with_tetris(|game| game.locks())
}

/// How many rows the last lock cleared.
#[unsafe(no_mangle)]
pub extern "C" fn stardust_tetris_cleared_count() -> u32 {
    with_tetris(|game| game.cleared().len() as u32)
}

#[cfg(test)]
mod tests {
    use super::*;
    use stardust_core::{Board, Mode};

    /// The exports share one global session, so tests that use them take turns.
    static GLOBAL: Mutex<()> = Mutex::new(());

    fn session(rows: [[u8; 4]; 4]) -> Session {
        let mut session = Session::new(1, 0);
        session.game.board = Board::from_rows(rows);
        session
    }

    #[test]
    fn slides_pack_into_their_fields() {
        let slide = Slide {
            from: (1, 2),
            to: (3, 0),
            rank: 11,
        };
        assert_eq!(pack_slide(&slide), 1 | 2 << 4 | 3 << 8 | 11 << 16);
        assert_eq!(pack_cell((3, 2)), 3 | 2 << 4);
    }

    #[test]
    fn direction_codes() {
        assert_eq!(direction(0), Some(Direction::Up));
        assert_eq!(direction(1), Some(Direction::Down));
        assert_eq!(direction(2), Some(Direction::Left));
        assert_eq!(direction(3), Some(Direction::Right));
        assert_eq!(direction(4), None);
    }

    #[test]
    fn move_records_what_the_page_animates() {
        let mut session = session([[1, 1, 0, 0], [0; 4], [0; 4], [0; 4]]);
        assert!(session.try_move(Direction::Left));
        assert_eq!(session.slides.len(), 2);
        assert_eq!(session.spawned.len(), 1);
    }

    #[test]
    fn blocked_move_clears_the_last_move() {
        let mut session = session([[1, 1, 0, 0], [0; 4], [0; 4], [0; 4]]);
        session.try_move(Direction::Left);
        session.game.board = Board::from_rows([[1, 2, 3, 4], [0; 4], [0; 4], [0; 4]]);
        assert!(!session.try_move(Direction::Left));
        assert!(session.slides.is_empty());
        assert!(session.spawned.is_empty());
    }

    #[test]
    fn win_message_blocks_moves_until_dismissed() {
        let mut session = session([[10, 10, 0, 0], [0; 4], [0; 4], [0; 4]]);
        assert!(session.try_move(Direction::Left));
        assert!(session.game.showing_win());
        assert!(!session.try_move(Direction::Right));
        session.game.continued = true;
        assert!(session.try_move(Direction::Right));
    }

    #[test]
    fn finished_game_refuses_moves() {
        let full = [[1, 2, 1, 2], [2, 1, 2, 1], [1, 2, 1, 2], [2, 1, 2, 1]];
        let mut session = session(full);
        assert!(session.game.over());
        assert!(!session.try_move(Direction::Left));
    }

    fn staged(cells: [u32; 16]) -> Staging {
        let mut staging = Staging::new(4);
        for (i, rank) in cells.into_iter().enumerate() {
            staging.set(i as u32, rank);
        }
        staging
    }

    fn valid_cells() -> [u32; 16] {
        let mut cells = [0; 16];
        cells[0] = 3;
        cells[5] = 11;
        cells[15] = 1;
        cells
    }

    #[test]
    fn restore_applies_valid_state() {
        let mut session = Session::new(1, 10);
        assert!(session.restore(&staged(valid_cells()), 40, true, true, 9));
        assert_eq!(session.game.board[0][0], 3);
        assert_eq!(session.game.board[1][1], 11);
        assert_eq!(session.game.board[3][3], 1);
        assert_eq!(session.game.score, 40);
        assert_eq!(session.game.best, 40);
        assert!(session.game.won && session.game.continued);
        assert!(!session.game.showing_win());
    }

    #[test]
    fn restore_keeps_a_higher_best() {
        let mut session = Session::new(1, 500);
        assert!(session.restore(&staged(valid_cells()), 40, false, false, 9));
        assert_eq!(session.game.best, 500);
    }

    #[test]
    fn restored_win_and_finished_game_show_their_messages() {
        let mut session = Session::new(1, 0);
        assert!(session.restore(&staged(valid_cells()), 8, true, false, 3));
        assert!(session.game.showing_win());
        let full = [1, 2, 1, 2, 2, 1, 2, 1, 1, 2, 1, 2, 2, 1, 2, 1];
        assert!(session.restore(&staged(full), 8, false, false, 3));
        assert!(session.game.over());
        assert!(!session.try_move(Direction::Left));
    }

    #[test]
    fn restore_rejects_invalid_state_and_leaves_the_game_alone() {
        let mut session = Session::new(1, 7);
        session.game.score = 12;
        let board = session.game.board;

        let mut bad_rank = valid_cells();
        bad_rank[2] = 12;
        let mut rank_99 = Staging::new(4);
        assert!(!rank_99.set(0, 99));
        let mut bad_index = staged(valid_cells());
        assert!(!bad_index.set(16, 1));
        let mut partial = Staging::new(4);
        for i in 0..15 {
            partial.set(i, 1);
        }
        let mut twice = staged(valid_cells());
        assert!(!twice.set(3, 1));
        let mut blocked = staged(valid_cells());
        blocked.blocked[4] = true; // the 4x4 board has no blocked cells
        let mut wrong_size = staged(valid_cells());
        wrong_size.size = 5;

        let rejected = [
            staged(bad_rank),
            rank_99,
            bad_index,
            partial,
            staged([0; 16]),
            twice,
            blocked,
            wrong_size,
        ];
        for saved in &rejected {
            assert!(!session.restore(saved, 5, false, false, 1));
        }
        // Scoring, winning or continuing without a move is impossible.
        assert!(!session.restore(&staged(valid_cells()), 5, false, false, 0));
        assert!(!session.restore(&staged(valid_cells()), 0, true, false, 0));
        // Continuing without having won is impossible.
        assert!(!session.restore(&staged(valid_cells()), 5, false, true, 1));

        assert_eq!(session.game.board, board);
        assert_eq!(session.game.score, 12);
        assert_eq!(session.game.best, 7);
        assert!(!session.game.won && !session.game.continued);
    }

    #[test]
    fn restore_exports_validate_and_reset_between_loads() {
        let _turn = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
        stardust_init(1, 0);
        stardust_restore_begin();
        assert_eq!(stardust_restore_cell(0, 99), 0);
        for i in 1..16 {
            stardust_restore_cell(i, 1);
        }
        assert_eq!(stardust_restore_commit(4, 0, 0, 2), 0);

        stardust_restore_begin();
        for i in 0..16 {
            assert_eq!(stardust_restore_cell(i, (i % 3) + 1), 1);
        }
        assert_eq!(stardust_restore_commit(4, 2, 0, 2), 0);
        assert_eq!(stardust_restore_commit(4, 0, 0, 2), 0); // staging was consumed
        stardust_restore_begin();
        for i in 0..16 {
            stardust_restore_cell(i, (i % 3) + 1);
        }
        assert_eq!(stardust_restore_commit(4, 0, 0, 2), 1);
        assert_eq!(stardust_score(), 4);
        assert_eq!(stardust_best(), 4);
        assert_eq!(stardust_cell(0, 1), 2);
    }

    #[test]
    fn restore_sets_moves_and_zero_moves_allows_themes() {
        let mut session = Session::new(1, 0);
        assert!(session.restore(&staged(valid_cells()), 0, false, false, 0));
        assert_eq!(session.game.moves, 0);
        assert!(session.game.can_switch_theme());
        assert!(session.restore(&staged(valid_cells()), 0, false, false, 4));
        assert_eq!(session.game.moves, 4);
        assert!(!session.game.can_switch_theme());
        assert!(session.restore(&staged(valid_cells()), 40, false, false, 1));
        assert!(!session.game.can_switch_theme());
    }

    #[test]
    fn theme_exports() {
        let _turn = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
        stardust_init(1, 0);
        let past = THEMES.len() as u32; // one past the last theme
        assert_eq!(stardust_theme_count(), past);
        assert_eq!(stardust_theme(), 0);
        assert_eq!(stardust_can_switch_theme(), 1);
        assert_eq!(stardust_set_theme(past), 0);
        // Only the root is unlocked at first.
        let botany = stardust_core::theme_index("botany").unwrap() as u32;
        assert_eq!(stardust_theme_available(botany), 0);
        assert_eq!(stardust_set_theme(botany), 0);
        with_session(|session| session.unlocks.earn(1000));
        assert_eq!(
            stardust_unlock(tree::node_index("botany").unwrap() as u32),
            1
        );
        assert_eq!(stardust_theme_available(botany), 1);
        assert_eq!(stardust_set_theme(botany), 1);
        assert_eq!(stardust_theme(), botany);
        assert_eq!(stardust_theme_id_len(1), 7);
        assert_eq!(stardust_theme_name_len(0), 5);
        assert_eq!(
            stardust_theme_win_len(1),
            "You trained a Wizard!".len() as u32
        );
        assert!(stardust_theme_id_ptr(past).is_null());
        assert!(stardust_theme_name_ptr(past).is_null());
        assert!(stardust_theme_win_ptr(past).is_null());
        assert_eq!(stardust_theme_win_len(past), 0);

        // Mid-game switching is refused, and the board is untouched.
        with_session(|session| {
            session.game.board = Board::from_rows([[1, 1, 0, 0], [0; 4], [0; 4], [0; 4]]);
        });
        assert_eq!(stardust_try_move(2), 1);
        assert_eq!(stardust_moves(), 1);
        assert_eq!(stardust_can_switch_theme(), 0);
        let (score, cell) = (stardust_score(), stardust_cell(0, 0));
        assert_eq!(stardust_set_theme(0), 0);
        assert_eq!(stardust_set_theme(botany), 1); // already current
        assert_eq!(stardust_theme(), botany);
        assert_eq!((stardust_score(), stardust_cell(0, 0)), (score, cell));
        stardust_new_game();
        assert_eq!(stardust_moves(), 0);
        assert_eq!(stardust_theme(), botany); // survives a new game
        assert_eq!(stardust_set_theme(0), 1);
    }

    #[test]
    fn theme_fits_reports_each_theme_on_each_board() {
        let (themes, modes) = (THEMES.len() as u32, MODES.len() as u32);
        for theme in 0..themes {
            for mode in 0..modes {
                let fits = THEMES[theme as usize].fits(&MODES[mode as usize]);
                assert_eq!(stardust_theme_fits(theme, mode), fits as u32);
            }
            // Tetris climbs all 12 tiers, so only 12-tier themes fit it.
            let twelve = THEMES[theme as usize].tiers.len() == 12;
            assert_eq!(stardust_theme_fits(theme, modes), twelve as u32);
            assert_eq!(stardust_theme_fits(theme, modes + 1), 0);
            // Every theme has an 11- or 12-tier ladder, so it fits the 4x4 board.
            // Only 12-tier themes fit the larger boards.
            assert_eq!(stardust_theme_fits(theme, 0), 1);
            let count = stardust_tier_count(theme);
            assert!(count == 11 || count == 12);
            assert_eq!(stardust_theme_fits(theme, 1), (count == 12) as u32);
        }
        assert_eq!(stardust_theme_fits(themes, 0), 0);
    }

    #[test]
    fn tree_exports_describe_and_unlock_nodes() {
        let _turn = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
        stardust_init(1, 0);
        let count = stardust_node_count();
        assert_eq!(count as usize, TREE.len());
        assert_eq!(stardust_node_theme(0), 0);
        assert_eq!(stardust_node_theme(count), -1);
        assert_eq!(stardust_node_cost(0), 0);
        assert_eq!(stardust_node_requirement_count(0), 0);
        assert_eq!(stardust_node_place(0), 0);
        assert_eq!(stardust_node_branch_len(0), "Science".len() as u32);
        assert!(stardust_node_branch_ptr(count).is_null());
        let minerals = tree::node_index("minerals").unwrap() as u32;
        let fusion = tree::node_index("fusion").unwrap() as u32;
        assert_eq!(stardust_node_requirement_count(minerals), 1);
        assert_eq!(stardust_node_requirement(minerals, 0), fusion as i32);
        assert_eq!(stardust_node_requirement(minerals, 1), -1);
        assert_eq!(stardust_node_place(minerals), 2);
        assert_eq!(stardust_node_unlocked(0), 1);
        assert_eq!(stardust_node_available(minerals), 0);
        assert_eq!(stardust_dust(), 0);
        assert_eq!(stardust_unlock(fusion), 0);

        // A save loads without spending, and a reload starts over.
        stardust_unlocks_begin(40);
        assert_eq!(stardust_unlocks_restore(fusion), 1);
        assert_eq!(stardust_unlocks_restore(count), 0);
        assert_eq!(stardust_dust(), 40);
        assert_eq!(stardust_node_unlocked(fusion), 1);
        assert_eq!(stardust_node_available(minerals), 1);
        assert_eq!(stardust_unlock(minerals), 0); // too poor
        stardust_unlocks_begin(stardust_node_cost(minerals));
        assert_eq!(stardust_node_unlocked(fusion), 0);
        assert_eq!(stardust_unlocks_restore(fusion), 1);
        assert_eq!(stardust_unlock(minerals), 1);
        assert_eq!(stardust_dust(), 0);

        // Merges of rank 6 and up earn stardust.
        with_session(|session| {
            session.game.board = Board::from_rows([[5, 5, 0, 0], [0; 4], [0; 4], [0; 4]]);
        });
        assert_eq!(stardust_try_move(2), 1);
        assert_eq!(stardust_dust(), 1);

        // The page refunds a retired node from its id and cost.
        assert_eq!(stardust_retired_count() as usize, tree::RETIRED.len());
        assert_eq!(stardust_retired_id_len(0), "notes".len() as u32);
        assert!(!stardust_retired_id_ptr(0).is_null());
        assert!(stardust_retired_id_ptr(stardust_retired_count()).is_null());
        assert_eq!(stardust_retired_id_len(stardust_retired_count()), 0);
        assert_eq!(stardust_retired_cost(0), tree::RETIRED[0].cost);
        assert_eq!(stardust_retired_cost(stardust_retired_count()), 0);
        stardust_unlocks_begin(5);
        assert_eq!(stardust_dust(), 5);
    }

    #[test]
    fn a_best_score_from_elsewhere_only_raises_this_one() {
        let _turn = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
        stardust_init(1, 40);
        stardust_raise_best(30);
        assert_eq!(stardust_best(), 40);
        stardust_raise_best(64);
        assert_eq!((stardust_best(), stardust_score()), (64, 0));
    }

    #[test]
    fn unlocking_waits_until_themes_can_switch() {
        let _turn = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
        stardust_init(1, 0);
        let fusion = tree::node_index("fusion").unwrap() as u32;
        let botany = tree::node_index("botany").unwrap() as u32;
        with_session(|session| {
            session.unlocks.earn(1000);
            session.game.board = Board::from_rows([[1, 1, 0, 0], [0; 4], [0; 4], [0; 4]]);
        });
        assert_eq!(stardust_can_unlock(), 1);
        assert_eq!(stardust_try_move(2), 1);
        // Mid-game, an affordable node stays locked and nothing is spent.
        assert_eq!(stardust_can_unlock(), 0);
        assert_eq!(stardust_unlock(fusion), 0);
        assert_eq!(stardust_node_unlocked(fusion), 0);
        assert_eq!(stardust_dust(), 1000);
        // A new game allows it again.
        stardust_new_game();
        assert_eq!(stardust_can_unlock(), 1);
        assert_eq!(stardust_unlock(fusion), 1);

        // Tetris follows its own switching rule.
        assert_eq!(stardust_set_mode(TETRIS_MODE as u32, 0), 1);
        assert_eq!(stardust_can_unlock(), 1);
        lock_a_piece();
        assert_eq!(stardust_can_unlock(), 0);
        assert_eq!(stardust_unlock(botany), 0);
        stardust_new_game();
        assert_eq!(stardust_unlock(botany), 1);
    }

    #[test]
    fn tier_exports_describe_every_tier() {
        let past = THEMES.len() as u32; // one past the last theme
        assert_eq!(stardust_tier_count(0), 12);
        assert_eq!(stardust_tier_count(past), 0);
        assert_eq!(stardust_tier_name_len(0, 0), 4);
        // Tier 1 of Scale is Virus, which only 12-tier boards use.
        assert_eq!(stardust_tier_name_len(0, 1), 5);
        assert_eq!(stardust_tier_glyph(0, 11), '🌌' as u32);
        assert_eq!(stardust_tier_name_len(1, 6), 5); // Druid
        assert_eq!(stardust_tier_glyph(0, 12), 0);
        assert_eq!(stardust_tier_glyph(1, 11), '🧙' as u32);
        assert_eq!(stardust_tier_glyph(2, 11), '💎' as u32);
        assert_eq!(stardust_tier_glyph(3, 11), '🟢' as u32);
        assert_eq!(stardust_tier_glyph(4, 11), '🌐' as u32);
        assert_eq!(stardust_tier_glyph(5, 11), '📱' as u32);
        assert_eq!(stardust_tier_glyph(6, 11), '🌸' as u32);
        assert_eq!(stardust_tier_glyph(7, 11), '🦣' as u32);
        assert_eq!(stardust_tier_glyph(8, 11), '🧍' as u32);
        assert_eq!(stardust_tier_glyph(9, 11), '🐠' as u32);
        assert_eq!(stardust_tier_glyph(10, 11), '🐉' as u32);
        assert_eq!(stardust_tier_glyph(11, 11), '🎤' as u32);
        assert_eq!(stardust_tier_count(15), 11); // Syntax has no extra tier.
        assert_eq!(stardust_tier_glyph(15, 10), '💎' as u32);
        assert_eq!(stardust_tier_glyph(15, 11), 0);
        assert_eq!(stardust_tier_glyph(past, 0), 0);
        assert_eq!(stardust_tier_name_len(0, 12), 0);
        assert!(stardust_tier_name_ptr(0, 12).is_null());
        assert!(stardust_tier_name_ptr(past, 0).is_null());
        // Full names match short names except where a name is abbreviated.
        assert_eq!(stardust_tier_full_name_len(0, 0), 4); // Atom
        assert_eq!(
            stardust_tier_full_name_ptr(0, 0),
            stardust_tier_name_ptr(0, 0)
        );
        let thinkers = stardust_core::theme_index("philosophers").unwrap() as u32;
        assert_eq!(stardust_tier_count(thinkers), 12);
        assert_eq!(stardust_tier_name_len(thinkers, 1), "Schopen.".len() as u32);
        assert_eq!(
            stardust_tier_full_name_len(thinkers, 1),
            "Schopenhauer".len() as u32
        );
        assert_eq!(stardust_tier_glyph(thinkers, 11), '🚪' as u32);
        assert_eq!(stardust_tier_full_name_len(0, 12), 0);
        assert!(stardust_tier_full_name_ptr(0, 12).is_null());
        assert!(stardust_tier_full_name_ptr(past, 0).is_null());
    }

    #[test]
    fn tier_index_follows_the_current_board() {
        let _turn = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
        stardust_init(1, 0);
        // The 4x4 board has 11 tiers, so Scale skips Virus.
        assert_eq!(stardust_tier_index(0, 1), 0);
        assert_eq!(stardust_tier_index(0, 2), 2);
        assert_eq!(stardust_tier_index(0, 11), 11);
        assert_eq!(stardust_tier_index(0, 12), -1);
        assert_eq!(stardust_tier_index(0, 0), -1);
        assert_eq!(stardust_tier_index(THEMES.len() as u32, 1), -1);
        static TWELVE: Mode = Mode {
            id: "twelve",
            name: "Twelve",
            size: 4,
            blocked: 0,
            spawns: 1,
            top_rank: 12,
        };
        with_session(|session| session.game.set_mode(&TWELVE, 0));
        assert_eq!(stardust_tier_index(0, 2), 1);
        assert_eq!(stardust_tier_index(0, 12), 11);
        stardust_init(1, 0);
    }

    #[test]
    fn sprite_themes_draw_every_tier() {
        for theme in 0..=THEMES.len() as u32 {
            let expected = THEMES
                .get(theme as usize)
                .is_some_and(|t| sprites::for_theme(t.id).is_some());
            let count = stardust_tier_count(theme);
            for tier in 0..count {
                assert_eq!(stardust_tier_has_sprite(theme, tier), expected as u32);
            }
            assert_eq!(stardust_tier_has_sprite(theme, count), 0);
            assert_eq!(stardust_tier_has_sprite(theme, MAX_RANK as u32), 0);
        }
    }

    #[test]
    fn sprites_are_in_tier_order() {
        for theme in &THEMES {
            let Some(sprites) = sprites::for_theme(theme.id) else {
                continue;
            };
            assert_eq!(theme.tiers.len(), sprites.len(), "{}", theme.id);
            for (tier, sprite) in theme.tiers.iter().zip(sprites) {
                assert_eq!(tier.name, sprite.name, "{}", theme.id);
            }
        }
    }

    #[test]
    fn label_themes_label_every_tier() {
        for theme in 0..=THEMES.len() as u32 {
            let labels = THEMES
                .get(theme as usize)
                .and_then(|t| labels::for_theme(t.id));
            let count = stardust_tier_count(theme);
            for tier in 0..count {
                let expected = labels.map_or(0, |l| l[tier as usize].len() as u32);
                assert_eq!(
                    stardust_tier_has_label(theme, tier),
                    labels.is_some() as u32
                );
                assert_eq!(stardust_tier_label_len(theme, tier), expected);
                assert_eq!(
                    stardust_tier_label_ptr(theme, tier).is_null(),
                    labels.is_none()
                );
            }
            assert_eq!(stardust_tier_has_label(theme, count), 0);
            assert!(stardust_tier_label_ptr(theme, count).is_null());
            assert_eq!(stardust_tier_has_label(theme, MAX_RANK as u32), 0);
            assert!(stardust_tier_label_ptr(theme, MAX_RANK as u32).is_null());
        }
    }

    #[test]
    fn labels_match_their_themes_tiers() {
        for theme in &THEMES {
            let Some(labels) = labels::for_theme(theme.id) else {
                continue;
            };
            assert_eq!(theme.tiers.len(), labels.len(), "{}", theme.id);
        }
    }

    #[test]
    fn no_theme_has_both_sprites_and_labels() {
        for theme in &THEMES {
            let both =
                sprites::for_theme(theme.id).is_some() && labels::for_theme(theme.id).is_some();
            assert!(!both, "{}", theme.id);
        }
        assert!(labels::for_theme("phonemes").is_none());
        assert!(sprites::for_theme("phonemes").is_some());
        assert!(labels::for_theme("databases").is_none());
        assert!(sprites::for_theme("databases").is_some());
        assert!(labels::for_theme("indo-european").is_none());
        assert!(sprites::for_theme("indo-european").is_some());
    }

    #[test]
    fn sprite_pixels_pack_into_their_fields() {
        // Row 0 of the Bard: transparent, then its red feather from column 10.
        let fantasy = stardust_core::theme_index("fantasy").unwrap() as u32;
        assert_eq!(stardust_tier_sprite_pixel(fantasy, 0, 0, 0), 0);
        assert_eq!(stardust_tier_sprite_pixel(fantasy, 0, 10, 0), 0x01e8_4838);
        assert_eq!(stardust_tier_sprite_pixel(fantasy, 0, 16, 0), 0);
        assert_eq!(stardust_tier_sprite_pixel(THEMES.len() as u32, 0, 9, 0), 0);
        assert_eq!(
            (stardust_sprite_width(), stardust_sprite_height()),
            (16, 24)
        );
    }

    /// A bigger board with blocked cells and two spawns, like the modes to come.
    static WALLED: Mode = Mode {
        id: "test",
        name: "Test",
        size: 5,
        blocked: 2,
        spawns: 2,
        top_rank: 11,
    };

    #[test]
    fn moves_report_every_spawned_tile() {
        let mut session = Session::new(1, 0);
        session.game.set_mode(&WALLED, 0);
        let mut moved = false;
        for direction in [Direction::Left, Direction::Right, Direction::Up] {
            if session.try_move(direction) {
                moved = true;
                break;
            }
        }
        assert!(moved);
        assert_eq!(session.spawned.len(), 2);
        for &(r, c) in &session.spawned {
            assert!(matches!(session.game.board[r][c], 1 | 2));
        }
    }

    #[test]
    fn restore_loads_blocked_cells_on_a_bigger_board() {
        let mut session = Session::new(1, 0);
        session.game.set_mode(&WALLED, 0);
        let mut staging = Staging::new(5);
        for i in 0..25 {
            assert!(match i {
                6 | 18 => staging.block(i),
                0 => staging.set(i, 11),
                _ => staging.set(i, 0),
            });
        }
        assert!(session.restore(&staging, 1024, true, false, 300));
        let board = &session.game.board;
        assert_eq!(board.size(), 5);
        assert!(board.is_blocked((1, 1)) && board.is_blocked((3, 3)));
        assert_eq!(board.blocked_count(), 2);
        assert_eq!(board[0][0], 11);

        // The mode's number of blocked cells must match.
        let mut one_wall = Staging::new(5);
        for i in 0..25 {
            if i == 6 {
                one_wall.block(i);
            } else {
                one_wall.set(i, (i == 0) as u32);
            }
        }
        assert!(!session.restore(&one_wall, 0, false, false, 0));
        // A blocked cell can't also hold a tile.
        let mut both = Staging::new(5);
        assert!(both.set(6, 1));
        assert!(!both.block(6));
        assert!(both.bad);
    }

    #[test]
    fn board_exports_describe_the_current_board() {
        let _turn = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
        stardust_init(1, 0);
        assert_eq!(stardust_size(), 4);
        with_session(|session| {
            let mut board = Board::new(4);
            board.block((2, 1));
            board[0][0] = 3;
            session.game.board = board;
        });
        assert_eq!(stardust_blocked(2, 1), 1);
        assert_eq!(stardust_cell(2, 1), 0);
        assert_eq!((stardust_blocked(0, 0), stardust_cell(0, 0)), (0, 3));
        assert_eq!(stardust_blocked(9, 9), 0);
        assert_eq!(stardust_cell(4, 0), 0);
        assert_eq!(stardust_try_move(3), 1);
        assert_eq!(stardust_spawn_count(), 1);
        assert!(stardust_spawned(0) >= 0);
        assert_eq!(stardust_spawned(1), -1);
    }

    #[test]
    fn mode_exports() {
        let _turn = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
        stardust_init(1, 0);
        let past = TETRIS_MODE as u32 + 1;
        assert_eq!(stardust_mode_count(), past);
        assert_eq!(stardust_mode(), 0);
        assert_eq!(stardust_mode_id_len(0), 3);
        assert_eq!(stardust_mode_name_len(0), "4×4".len() as u32);
        assert_eq!(stardust_mode_rules(0), 4 | 1 << 16 | 11 << 24);
        assert!(stardust_mode_id_ptr(past).is_null());
        assert!(stardust_mode_name_ptr(past).is_null());
        assert_eq!(stardust_mode_rules(past), 0);
        assert_eq!(stardust_set_mode(past, 0), 0);
        assert_eq!(stardust_set_mode(0, 0), 1); // already current
        assert_eq!(stardust_mode_rules(1), 5 | 1 << 8 | 2 << 16 | 12 << 24);
        assert_eq!(stardust_mode_rules(2), 6 | 2 << 8 | 2 << 16 | 12 << 24);

        // Switching starts a new game on the new board with that board's best.
        assert_eq!(stardust_can_switch_mode(), 1);
        assert_eq!(stardust_set_mode(1, 300), 1);
        assert_eq!(
            (stardust_mode(), stardust_size(), stardust_best()),
            (1, 5, 300)
        );
        let blocked: u32 = (0..5)
            .flat_map(|r| (0..5).map(move |c| stardust_blocked(r, c)))
            .sum();
        assert_eq!(blocked, 1);

        // Mid-game, the board can't change.
        let moved = (0..4).any(|d| stardust_try_move(d) == 1);
        assert!(moved);
        assert_eq!(stardust_can_switch_mode(), 0);
        assert_eq!(stardust_set_mode(0, 0), 0);
        assert_eq!(stardust_mode(), 1);
        stardust_new_game();
        assert_eq!(stardust_set_mode(0, 7), 1);
        assert_eq!((stardust_mode(), stardust_best()), (0, 7));
    }

    /// Unlocks every theme in the theme tree, for tests about other rules.
    fn unlock_everything() {
        with_session(|session| {
            session.unlocks.earn(u32::MAX);
            while let Some(node) = session.unlocks.cheapest_affordable() {
                session.unlocks.unlock(node);
            }
        });
    }

    /// Plays Tetris pieces straight down until one has locked.
    fn lock_a_piece() {
        assert_eq!(stardust_tetris_act(3), 1);
    }

    #[test]
    fn tetris_is_the_mode_after_the_boards() {
        let _turn = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
        stardust_init(1, 0);
        unlock_everything();
        let tetris = TETRIS_MODE as u32;
        let id = stardust_mode_id_ptr(tetris);
        assert!(!id.is_null());
        assert_eq!(stardust_mode_id_len(tetris), "tetris".len() as u32);
        assert_eq!(stardust_mode_name_len(tetris), "Tetris".len() as u32);
        assert_eq!(stardust_mode_rules(tetris), 12 << 24);

        assert_eq!(stardust_set_theme(2), 1);
        assert_eq!(stardust_set_mode(tetris, 900), 1);
        assert_eq!(stardust_mode(), tetris);
        // The theme and the best score carry over, and Tetris climbs every tier.
        assert_eq!(stardust_theme(), 2);
        assert_eq!((stardust_score(), stardust_best()), (0, 900));
        assert_eq!(stardust_tier_index(0, 2), 1);
        assert_eq!(stardust_tier_index(0, 12), 11);
        assert_eq!(stardust_moves(), 0);
        assert_eq!(stardust_try_move(1), 0, "tiles don't slide in Tetris");
        stardust_restore_begin();
        assert_eq!(stardust_restore_commit(0, 0, 0, 0), 0);

        // Before the first piece moves, the theme and board can change.
        assert_eq!(stardust_can_switch_theme(), 1);
        assert_eq!(stardust_set_theme(3), 1);
        lock_a_piece();
        assert_eq!(stardust_moves(), 1);
        assert!(stardust_score() > 0);
        assert_eq!(stardust_can_switch_theme(), 0);
        assert_eq!(stardust_set_theme(4), 0);
        assert_eq!(stardust_set_mode(0, 0), 0);

        // A new game allows switching again, and leaving Tetris starts a new
        // merge game with the theme Tetris had.
        stardust_new_game();
        assert_eq!(stardust_score(), 0);
        assert_eq!(stardust_set_mode(0, 5), 1);
        assert_eq!(
            (stardust_mode(), stardust_theme(), stardust_best()),
            (0, 3, 5)
        );
        assert_eq!(stardust_tier_index(0, 2), 2, "4x4 skips Scale's extra tier");
    }

    #[test]
    fn leaving_tetris_always_starts_a_new_merge_game() {
        let _turn = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
        stardust_init(1, 0);
        assert!((0..4).any(|d| stardust_try_move(d) == 1));
        // The win message lets the board change mid-game.
        with_session(|session| session.game.won = true);
        assert_eq!(stardust_set_mode(TETRIS_MODE as u32, 0), 1);
        assert_eq!(stardust_set_mode(0, 0), 1);
        assert_eq!((stardust_moves(), stardust_won()), (0, 0));
    }

    #[test]
    fn tetris_exports_describe_the_well() {
        let _turn = GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
        stardust_init(1, 0);
        assert_eq!(stardust_set_mode(TETRIS_MODE as u32, 0), 1);
        assert_eq!(
            (stardust_tetris_width(), stardust_tetris_height()),
            (10, 20)
        );
        assert_eq!(stardust_tetris_started(), 0);
        stardust_tetris_tick(5000);
        assert_eq!(stardust_tetris_started(), 0, "ticks don't start the game");

        let piece = stardust_tetris_piece();
        assert!((1..=7).contains(&piece));
        let next = stardust_tetris_preview(0);
        assert!((1..=7).contains(&next));
        assert_eq!(stardust_tetris_preview(stardust_tetris_preview_count()), 0);
        // Freshly appeared pieces sit at the top of the well, some cells above it.
        for i in 0..4 {
            let packed = stardust_tetris_piece_cell(i);
            let (row, col) = ((packed & 255) as i32 - 4, packed >> 8);
            assert!(
                (-2..=0).contains(&row) && (3..=6).contains(&col),
                "{row} {col}"
            );
            let ghost = stardust_tetris_ghost_cell(i);
            assert!((ghost & 255) as i32 - 4 >= 18);
        }

        assert_eq!(stardust_tetris_act(99), 0);
        lock_a_piece();
        assert_eq!(stardust_tetris_started(), 1);
        assert_eq!(stardust_tetris_locks(), 1);
        assert_eq!(stardust_tetris_cleared_count(), 0);
        assert_eq!(stardust_tetris_piece(), next);
        let settled = (0..20)
            .flat_map(|r| (0..10).map(move |c| stardust_tetris_cell(r, c)))
            .filter(|&p| p == piece)
            .count();
        assert_eq!(settled, 4);
        assert_eq!(stardust_tetris_cell(20, 0), 0);
        assert_eq!(stardust_tetris_cell(0, 10), 0);
        assert_eq!((stardust_tetris_level(), stardust_tetris_lines()), (1, 0));

        assert_eq!(stardust_tetris_held(), 0);
        assert_eq!(stardust_tetris_act(6), 1);
        assert_eq!(stardust_tetris_held(), next);
        assert_eq!(stardust_tetris_can_hold(), 0);

        assert_eq!(stardust_tetris_set_paused(1), 1);
        assert_eq!(stardust_tetris_paused(), 1);
        assert_eq!(stardust_tetris_act(0), 0);
        assert_eq!(stardust_tetris_set_paused(0), 1);
    }

    #[test]
    fn tetris_pieces_and_levels_map_to_tiers() {
        // The O piece is a 2x2 square in the top-left of its box.
        let o = 2;
        let cells: Vec<u32> = (0..4).map(|i| stardust_tetris_shape_cell(o, i)).collect();
        assert_eq!(cells, [0, 1 << 4, 1, 1 | 1 << 4]);
        assert_eq!(stardust_tetris_shape_cell(0, 0), 0);
        assert_eq!(stardust_tetris_shape_cell(8, 0), 0);

        let tiers: Vec<i32> = (1..=7u32).map(|p| stardust_tetris_piece_tier(p)).collect();
        assert_eq!(tiers.len(), 7);
        assert!(tiers.iter().all(|&t| (0..11).contains(&t)));
        assert_eq!(stardust_tetris_piece_tier(0), -1);
        assert_eq!(stardust_tetris_piece_tier(8), -1);
        assert_eq!(stardust_tetris_level_tier(1), 0);
        assert_eq!(stardust_tetris_level_tier(12), 11);
        assert_eq!(stardust_tetris_level_tier(30), 11);
    }

    #[test]
    fn well_cells_pack_with_an_offset_for_hidden_rows() {
        assert_eq!(pack_well_cell((-2, 3)), 2 | 3 << 8);
        assert_eq!(pack_well_cell((19, 9)), 23 | 9 << 8);
    }
}
