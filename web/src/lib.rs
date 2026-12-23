//! WebAssembly exports for the page. `web/www/app.js` is the other side
//! of this interface, so change the two together.
//!
//! These are plain exported functions rather than wasm-bindgen bindings, so
//! the page can load the module with no generated code or extra dependency.

#[cfg(test)]
mod colors;

use std::sync::Mutex;

use stardust_core::tree::{self, TREE, Unlocks};
use stardust_core::{Cell, Direction, Game, MAX_RANK, MAX_SIZE, MODES, Slide, THEMES, score_of};

struct Session {
    game: Game,
    unlocks: Unlocks,
    slides: Vec<Slide>,
    spawned: Vec<Cell>,
}

impl Session {
    fn new(seed: u32, best: u32) -> Self {
        Session {
            game: Game::new(seed as u64, best),
            unlocks: Unlocks::new(),
            slides: Vec::new(),
            spawned: Vec::new(),
        }
    }

    /// Replaces the running game with a saved one. Returns false and changes
    /// nothing if the saved state is impossible. The random generator keeps
    /// its fresh seed. The score comes from the board, and the best score is
    /// raised to at least that.
    fn restore(&mut self, saved: &Staging, won: bool, continued: bool, moves: u32) -> bool {
        let mode = self.game.mode();
        let cells = mode.size * mode.size;
        let all_set = saved.size == mode.size && saved.filled == (1 << cells) - 1;
        let empty = saved.cells.iter().all(|&rank| rank == 0);
        let blocked = saved.blocked.iter().filter(|&&b| b).count();
        let too_high = saved.cells.iter().any(|&rank| rank > mode.top_rank);
        // Winning takes at least one move.
        let no_moves_yet = moves == 0 && won;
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
        self.game.score = score_of(&self.game.board);
        self.game.best = self.game.best.max(self.game.score);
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
        if self.game.showing_win() || self.game.over() {
            return false;
        }
        let Some((result, spawned)) = self.game.try_move(direction) else {
            return false;
        };
        self.unlocks.earn(result.gained);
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
        session.game.reset();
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
        if session.game.showing_win() {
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
pub extern "C" fn stardust_restore_commit(won: u32, continued: u32, moves: u32) -> u32 {
    let staged = std::mem::replace(&mut *STAGING.lock().unwrap(), Staging::new(0));
    if won > 1 || continued > 1 {
        return 0;
    }
    with_session(|session| session.restore(&staged, won == 1, continued == 1, moves) as u32)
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
    with_session(|session| session.game.score)
}

#[unsafe(no_mangle)]
pub extern "C" fn stardust_best() -> u32 {
    with_session(|session| session.game.best)
}

/// Raises the current mode's best score, as when a cloud save has a higher
/// one. Never lowers it, and leaves the game in progress alone.
#[unsafe(no_mangle)]
pub extern "C" fn stardust_raise_best(best: u32) {
    with_session(|session| {
        session.game.best = best.max(session.game.best);
    })
}

/// About how much stardust a best score from when scores were points is worth.
#[unsafe(no_mangle)]
pub extern "C" fn stardust_dust_from_points(points: u32) -> u32 {
    stardust_core::dust_from_points(points)
}

/// Whether the top tile has been reached, even if the message was dismissed.
#[unsafe(no_mangle)]
pub extern "C" fn stardust_won() -> u32 {
    with_session(|session| session.game.won as u32)
}

/// Whether the player dismissed the win message and kept playing.
#[unsafe(no_mangle)]
pub extern "C" fn stardust_continued() -> u32 {
    with_session(|session| session.game.continued as u32)
}

#[unsafe(no_mangle)]
pub extern "C" fn stardust_showing_win() -> u32 {
    with_session(|session| session.game.showing_win() as u32)
}

#[unsafe(no_mangle)]
pub extern "C" fn stardust_over() -> u32 {
    with_session(|session| session.game.over() as u32)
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

/// How many moves the current game has had.
#[unsafe(no_mangle)]
pub extern "C" fn stardust_moves() -> u32 {
    with_session(|session| session.game.moves)
}

/// How many modes there are.
#[unsafe(no_mangle)]
pub extern "C" fn stardust_mode_count() -> u32 {
    MODES.len() as u32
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
        let Some(mode) = MODES.get(index) else {
            return 0;
        };
        if index == stardust_mode_of(session) {
            return 1;
        }
        if !session.game.can_switch_mode() {
            return 0;
        }
        session.game.set_mode(mode, best);
        session.slides.clear();
        session.spawned.clear();
        1
    })
}

fn stardust_mode_of(session: &Session) -> usize {
    let mode = session.game.mode();
    MODES.iter().position(|m| m == mode).unwrap_or(0)
}

/// Whether the mode may be changed now, which is when the theme may.
#[unsafe(no_mangle)]
pub extern "C" fn stardust_can_switch_mode() -> u32 {
    with_session(|session| session.game.can_switch_mode() as u32)
}

/// Where a mode's UTF-8 id is stored in the module's memory.
#[unsafe(no_mangle)]
pub extern "C" fn stardust_mode_id_ptr(mode: u32) -> *const u8 {
    MODES
        .get(mode as usize)
        .map_or(std::ptr::null(), |m| m.id.as_ptr())
}

#[unsafe(no_mangle)]
pub extern "C" fn stardust_mode_id_len(mode: u32) -> u32 {
    MODES.get(mode as usize).map_or(0, |m| m.id.len() as u32)
}

/// Where a mode's UTF-8 display name is stored.
#[unsafe(no_mangle)]
pub extern "C" fn stardust_mode_name_ptr(mode: u32) -> *const u8 {
    MODES
        .get(mode as usize)
        .map_or(std::ptr::null(), |m| m.name.as_ptr())
}

#[unsafe(no_mangle)]
pub extern "C" fn stardust_mode_name_len(mode: u32) -> u32 {
    MODES.get(mode as usize).map_or(0, |m| m.name.len() as u32)
}

/// A mode's rules. Bits, lowest first: size, blocked cells, spawns per move,
/// top rank (8 each).
#[unsafe(no_mangle)]
pub extern "C" fn stardust_mode_rules(mode: u32) -> u32 {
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
    with_session(|session| session.game.theme as u32)
}

/// Whether the theme may be changed now: before the first move, when the game
/// is over, or while the win message shows.
#[unsafe(no_mangle)]
pub extern "C" fn stardust_can_switch_theme() -> u32 {
    with_session(|session| session.game.can_switch_theme() as u32)
}

/// Whether a theme can be played on a mode's board, which needs tiers for its
/// top rank. 0 if either index is out of range.
#[unsafe(no_mangle)]
pub extern "C" fn stardust_theme_fits(theme: u32, mode: u32) -> u32 {
    match (THEMES.get(theme as usize), MODES.get(mode as usize)) {
        (Some(theme), Some(mode)) => theme.fits(mode) as u32,
        _ => 0,
    }
}

/// Whether a theme can be chosen in the current mode: it fits and it's
/// unlocked in the theme tree.
#[unsafe(no_mangle)]
pub extern "C" fn stardust_theme_available(index: u32) -> u32 {
    with_session(|session| {
        session
            .game
            .theme_available(index as usize, &session.unlocks) as u32
    })
}

/// Chooses a theme by index. Returns 1 if it is now the current theme, and 0
/// if the index is out of range, the theme doesn't fit the current board or
/// is locked, or switching isn't allowed (unless it is already current). The
/// board and score never change.
#[unsafe(no_mangle)]
pub extern "C" fn stardust_set_theme(index: u32) -> u32 {
    with_session(|session| {
        let index = index as usize;
        if !session.game.theme_available(index, &session.unlocks) {
            return 0;
        }
        if index as u32 != stardust_theme_of(session) {
            if !session.game.can_switch_theme() {
                return 0;
            }
            session.game.set_theme(index);
        }
        1
    })
}

/// Stardust the player has to spend. Moves earn it; see `tile_dust`.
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
    with_session(|session| session.game.can_unlock() as u32)
}

/// Unlocks a node and spends its cost. Returns 1 if it was unlocked now, and 0
/// if it was already, isn't available yet, costs more than the stardust, or
/// the game doesn't allow unlocking now (see `stardust_can_unlock`).
#[unsafe(no_mangle)]
pub extern "C" fn stardust_unlock(node: u32) -> u32 {
    with_session(|session| session.game.unlock(&mut session.unlocks, node as usize) as u32)
}

fn stardust_theme_of(session: &Session) -> u32 {
    session.game.theme as u32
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
        let top_rank = session.game.mode().top_rank;
        let fits = session.game.theme_fits(theme as usize);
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
        assert!(session.restore(&staged(valid_cells()), true, true, 9));
        assert_eq!(session.game.board[0][0], 3);
        assert_eq!(session.game.board[1][1], 11);
        assert_eq!(session.game.board[3][3], 1);
        // The rank 11 tile took 192 stardust to make.
        assert_eq!((session.game.score, session.game.best), (192, 192));
        assert!(session.game.won && session.game.continued);
        assert!(!session.game.showing_win());
    }

    #[test]
    fn restore_keeps_a_higher_best() {
        let mut session = Session::new(1, 500);
        assert!(session.restore(&staged(valid_cells()), false, false, 9));
        assert_eq!(session.game.best, 500);
    }

    #[test]
    fn restored_win_and_finished_game_show_their_messages() {
        let mut session = Session::new(1, 0);
        assert!(session.restore(&staged(valid_cells()), true, false, 3));
        assert!(session.game.showing_win());
        let full = [1, 2, 1, 2, 2, 1, 2, 1, 1, 2, 1, 2, 2, 1, 2, 1];
        assert!(session.restore(&staged(full), false, false, 3));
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
            assert!(!session.restore(saved, false, false, 1));
        }
        // Winning without a move is impossible.
        assert!(!session.restore(&staged(valid_cells()), true, false, 0));
        // Continuing without having won is impossible.
        assert!(!session.restore(&staged(valid_cells()), false, true, 1));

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
        assert_eq!(stardust_restore_commit(0, 0, 2), 0);

        stardust_restore_begin();
        for i in 0..16 {
            assert_eq!(stardust_restore_cell(i, (i % 3) + 1), 1);
        }
        assert_eq!(stardust_restore_commit(2, 0, 2), 0);
        assert_eq!(stardust_restore_commit(0, 0, 2), 0); // staging was consumed
        stardust_restore_begin();
        for i in 0..16 {
            stardust_restore_cell(i, (i % 3) + 1);
        }
        assert_eq!(stardust_restore_commit(0, 0, 2), 1);
        assert_eq!((stardust_score(), stardust_best()), (0, 0));
        assert_eq!(stardust_cell(0, 1), 2);
    }

    #[test]
    fn restore_sets_moves_and_zero_moves_allows_themes() {
        let mut session = Session::new(1, 0);
        assert!(session.restore(&staged(valid_cells()), false, false, 0));
        assert_eq!(session.game.moves, 0);
        assert!(session.game.can_switch_theme());
        assert!(session.restore(&staged(valid_cells()), false, false, 4));
        assert_eq!(session.game.moves, 4);
        assert!(!session.game.can_switch_theme());
        assert!(session.restore(&staged(valid_cells()), false, false, 1));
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
            assert_eq!(stardust_theme_fits(theme, modes), 0);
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
        assert!(session.restore(&staging, true, false, 300));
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
        assert!(!session.restore(&one_wall, false, false, 0));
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
        let past = MODES.len() as u32;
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
}
