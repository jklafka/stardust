//! Draws the game and connects it to player input.

use std::io::ErrorKind;
use std::time::Instant;

mod well;

use crate::best;
use crate::board;
use crate::input::{Event, parse_input, swipe_direction};
use crate::screen::{Screen, Style, text_width};
use crate::terminal;
use crate::theme;
use crate::unlocks;
use stardust_core::tetris::{self, Tetris};
use stardust_core::tree::{self, POINTS_GLYPH, TREE, Unlocks, dust_for_move};
use stardust_core::{Cell, Direction, Game, MAX_RANK, MODES, MoveResult, THEMES, Theme};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Layout {
    /// Cells along each side of the board.
    pub size: usize,
    pub tile_w: usize,
    pub tile_h: usize,
    pub gap_x: usize,
    pub gap_y: usize,
    pub pad_x: usize,
    pub pad_y: usize,
    pub panel: bool,
    pub width: usize,
    pub height: usize,
}

impl Layout {
    pub const fn board_w(&self) -> usize {
        self.size * self.tile_w + (self.size - 1) * self.gap_x + 2 * self.pad_x
    }

    pub const fn board_h(&self) -> usize {
        self.size * self.tile_h + (self.size - 1) * self.gap_y + 2 * self.pad_y
    }

    /// Tall enough tiles show the tier's name under its glyph.
    const fn shows_names(&self) -> bool {
        self.tile_h >= 5
    }
}

// Every board takes the same space on screen, so bigger boards have smaller
// tiles. Tiles under 5 rows show only the rank and glyph, and the panel names
// the tiers.

pub const WIDE: Layout = Layout {
    size: 4,
    tile_w: 10,
    tile_h: 5,
    gap_x: 2,
    gap_y: 1,
    pad_x: 2,
    pad_y: 0,
    panel: true,
    width: 71,
    height: 24,
};

/// For phones and other narrow terminals.
pub const COMPACT: Layout = Layout {
    size: 4,
    tile_w: 10,
    tile_h: 5,
    gap_x: 2,
    gap_y: 1,
    pad_x: 0,
    pad_y: 0,
    panel: false,
    width: 46,
    height: 25,
};

const SMALL_TILES: Layout = Layout {
    size: 5,
    tile_w: 6,
    tile_h: 3,
    gap_x: 2,
    gap_y: 1,
    pad_x: 6,
    pad_y: 2,
    ..WIDE
};

/// The wide and compact layouts for each board size, from 4 to 6.
const LAYOUTS: [[Layout; 2]; 3] = [
    [WIDE, COMPACT],
    [
        SMALL_TILES,
        Layout {
            pad_x: 4,
            ..COMPACT_SMALL_TILES
        },
    ],
    [
        Layout {
            size: 6,
            pad_x: 2,
            pad_y: 0,
            ..SMALL_TILES
        },
        Layout {
            size: 6,
            pad_x: 0,
            pad_y: 0,
            ..COMPACT_SMALL_TILES
        },
    ],
];

const COMPACT_SMALL_TILES: Layout = Layout {
    panel: false,
    width: COMPACT.width,
    height: COMPACT.height,
    ..SMALL_TILES
};

/// The roomiest layout for a board of this size that fits the terminal.
pub fn choose_layout(width: usize, height: usize, size: usize) -> Option<Layout> {
    let index = size.checked_sub(4).filter(|&i| i < LAYOUTS.len())?;
    LAYOUTS[index]
        .into_iter()
        .find(|layout| width >= layout.width && height >= layout.height)
}

/// The panel's first tier row, under the title, score, best, theme and board
/// rows and a heading.
const PANEL_TIERS_ROW: i32 = 7;

/// The panel's stardust row, a row below the longest tier list, with a hint
/// for the theme tree under it.
const PANEL_DUST_ROW: i32 = PANEL_TIERS_ROW + MAX_RANK as i32 + 1;

const BOARD_BG: u8 = 235;
const EMPTY_BG: u8 = 238;
const OVERLAY_BG: u8 = 17;
const ACCENT: u8 = 220;
const MUTED: u8 = 245;
const BRIGHT: u8 = 255;

const BLOCKED: Style = Style {
    fg: Some(EMPTY_BG),
    bg: Some(BOARD_BG),
    bold: false,
};

const fn fg(color: u8) -> Style {
    Style {
        fg: Some(color),
        bg: None,
        bold: false,
    }
}

const fn bold(color: u8) -> Style {
    Style {
        fg: Some(color),
        bg: None,
        bold: true,
    }
}

/// How an overlay line is drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Tone {
    Strong,
    Normal,
    Muted,
}

/// Lines in the theme tree overlay besides the nodes: a heading and a line
/// above them, and a line, a hint and the keys below. The lines next to the
/// nodes say when more of the tree is scrolled out of view.
const TREE_EXTRA_LINES: usize = 5;

const TREE_KEYS: &str = "w/s: pick  Enter: unlock/use  u: close";

/// Pads `text` on the left to `width` terminal columns.
fn pad_left(text: &str, width: usize) -> String {
    format!(
        "{}{text}",
        " ".repeat(width.saturating_sub(text_width(text)))
    )
}

/// Pads `text` on the right to `width` terminal columns.
fn pad_right(text: &str, width: usize) -> String {
    format!(
        "{text}{}",
        " ".repeat(width.saturating_sub(text_width(text)))
    )
}

/// A note that more of a scrolled list is out of view, or nothing.
fn more(shown: bool, side: &str) -> String {
    if shown {
        format!("more {side}")
    } else {
        String::new()
    }
}

fn theme_name(node: usize) -> &'static str {
    tree::theme_of(node).map_or(TREE[node].theme, |theme| THEMES[theme].name)
}

const SLIDE_STEPS: u32 = 10;
const SLIDE_FRAME_MS: u32 = 20;

pub struct App {
    pub game: Game,
    pub unlocks: Unlocks,
    /// The node chosen in the theme tree overlay, or None while it's closed.
    tree: Option<usize>,
    /// The node just unlocked in the tree, so its hint can celebrate it until
    /// the cursor moves on.
    just_unlocked: Option<usize>,
    pub tetris: Tetris,
    /// Tetris is the current mode, rather than the merge game.
    pub playing_tetris: bool,
    screen: Screen,
    layout: Option<Layout>,
    size: (usize, usize),
    origin: (i32, i32),
    press: Option<(i32, i32)>,
    /// More input is already waiting to be handled.
    queued: bool,
    /// When Tetris's clock last advanced.
    last_tick: Instant,
    /// What Tetris showed when last drawn, to tell when to draw again.
    tetris_seen: Option<well::Seen>,
}

impl App {
    pub fn new(game: Game, unlocks: Unlocks, tetris: Tetris, playing_tetris: bool) -> Self {
        App {
            game,
            unlocks,
            tree: None,
            just_unlocked: None,
            tetris,
            playing_tetris,
            last_tick: Instant::now(),
            tetris_seen: None,
            screen: Screen::new(0, 0),
            layout: None,
            size: (0, 0),
            origin: (0, 0),
            press: None,
            queued: false,
        }
    }

    /// Rebuilds the screen after a resize. Returns true if the size changed.
    fn check_size(&mut self) -> bool {
        let size = terminal::size();
        if size == self.size {
            return false;
        }
        self.size = size;
        self.relayout();
        true
    }

    /// Chooses the layout for the terminal's size and the board's size, and
    /// clears the screen so everything is redrawn.
    fn relayout(&mut self) {
        let size = self.size;
        self.screen = Screen::new(size.0, size.1);
        self.layout = if self.playing_tetris {
            well::choose_layout(size.0, size.1)
        } else {
            choose_layout(size.0, size.1, self.game.board.size())
        };
        if let Some(layout) = self.layout {
            self.origin = (
                (size.0 - layout.width) as i32 / 2,
                (size.1 - layout.height) as i32 / 2,
            );
        }
        terminal::write_out("\x1b[0m\x1b[2J");
    }

    /// The current board's index, with Tetris after the last of `MODES`.
    fn board_index(&self) -> usize {
        if self.playing_tetris {
            board::TETRIS
        } else {
            MODES
                .iter()
                .position(|m| m == self.game.mode())
                .unwrap_or(0)
        }
    }

    pub fn score(&self) -> u32 {
        if self.playing_tetris {
            self.tetris.score
        } else {
            self.game.score
        }
    }

    pub fn best(&self) -> u32 {
        if self.playing_tetris {
            self.tetris.best
        } else {
            self.game.best
        }
    }

    /// The current game's theme, by index.
    fn theme_index(&self) -> usize {
        if self.playing_tetris {
            self.tetris.theme
        } else {
            self.game.theme
        }
    }

    fn theme(&self) -> &'static Theme {
        &THEMES[self.theme_index()]
    }

    /// Whether the theme and board may change now.
    fn can_switch(&self) -> bool {
        if self.playing_tetris {
            self.tetris.can_switch_theme()
        } else {
            self.game.can_switch_theme()
        }
    }

    /// Whether the current game allows unlocking themes now. See `Game::unlock`.
    fn can_unlock(&self) -> bool {
        if self.playing_tetris {
            self.tetris.can_unlock()
        } else {
            self.game.can_unlock()
        }
    }

    /// Unlocks a node if the current game allows it now. Returns whether it was.
    fn unlock(&mut self, node: usize) -> bool {
        if self.playing_tetris {
            self.tetris.unlock(&mut self.unlocks, node)
        } else {
            self.game.unlock(&mut self.unlocks, node)
        }
    }

    /// Whether a theme can be played on the current board.
    fn theme_fits(&self, index: usize) -> bool {
        if self.playing_tetris {
            THEMES.get(index).is_some_and(tetris::theme_fits)
        } else {
            self.game.theme_fits(index)
        }
    }

    /// Whether a theme may be chosen: it fits the board and it's unlocked.
    fn theme_available(&self, index: usize) -> bool {
        self.theme_fits(index) && self.unlocks.theme_unlocked(THEMES[index].id)
    }

    fn set_theme(&mut self, index: usize) {
        if self.playing_tetris {
            self.tetris.set_theme(index);
        } else {
            self.game.set_theme(index);
        }
        theme::save(index);
    }

    /// Moves to the next available theme, if themes can change now.
    fn cycle_theme(&mut self) {
        if !self.can_switch() {
            return;
        }
        let current = self.theme_index();
        let next = (1..THEMES.len())
            .map(|step| (current + step) % THEMES.len())
            .find(|&i| self.theme_available(i));
        if let Some(index) = next {
            self.set_theme(index);
        }
    }

    /// Whether t would change the theme now: a second theme is unlocked.
    fn cyclable(&self) -> bool {
        self.can_switch()
            && (0..THEMES.len())
                .filter(|&i| self.theme_available(i))
                .nth(1)
                .is_some()
    }

    /// Starts a new game on the next board, with Tetris after the last one,
    /// if boards can change now. A theme that doesn't fit the new board falls
    /// back to the default.
    fn cycle_board(&mut self) {
        if !self.can_switch() {
            return;
        }
        let next = (self.board_index() + 1) % (board::TETRIS + 1);
        let theme = self.theme_index();
        if next == board::TETRIS {
            self.tetris.best = best::load(tetris::ID);
            self.tetris.theme = 0;
            self.tetris.set_theme(theme);
            self.tetris.reset();
            self.playing_tetris = true;
        } else {
            self.game.theme = theme;
            self.playing_tetris = false;
            let mode = &MODES[next];
            self.game.set_mode(mode, best::load(mode.id));
        }
        board::save(next);
        if self.theme_index() != theme {
            theme::save(self.theme_index());
        }
        self.relayout();
    }

    fn board_origin(&self, layout: &Layout) -> (i32, i32) {
        (
            self.origin.0,
            self.origin.1 + if layout.panel { 0 } else { 1 },
        )
    }

    /// Screen position of a board cell. Fractional cells are used mid-animation.
    fn cell_xy(&self, layout: &Layout, r: f32, c: f32) -> (i32, i32) {
        let (ox, oy) = self.board_origin(layout);
        let step_x = (layout.tile_w + layout.gap_x) as f32;
        let step_y = (layout.tile_h + layout.gap_y) as f32;
        (
            ox + layout.pad_x as i32 + (c * step_x).round() as i32,
            oy + layout.pad_y as i32 + (r * step_y).round() as i32,
        )
    }

    fn cell_pos(&self, layout: &Layout, (r, c): Cell) -> (i32, i32) {
        self.cell_xy(layout, r as f32, c as f32)
    }

    fn draw_tile(&mut self, layout: &Layout, (x, y): (i32, i32), rank: u8) {
        let tier = self.game.theme().tier(rank, self.game.mode().top_rank);
        let (w, h) = (layout.tile_w as i32, layout.tile_h);
        let text = Style {
            fg: Some(tier.fg),
            bg: Some(tier.bg),
            bold: false,
        };
        let strong = Style { bold: true, ..text };
        self.screen.fill(x, y, w as usize, h, tier.bg);
        self.screen.put(x + 1, y, &rank.to_string(), strong);
        self.screen.put(
            x + (w - 2) / 2,
            y + h as i32 / 2,
            tier.glyph.encode_utf8(&mut [0; 4]),
            text,
        );
        if layout.shows_names() {
            let name_x = x + (w - text_width(tier.name) as i32) / 2;
            self.screen.put(name_x, y + 3, tier.name, strong);
        }
    }

    /// The side panel: title, score, best, theme, board, the tier list with
    /// tiers up to `highest` lit, and the stardust.
    fn draw_panel(&mut self, px: i32, oy: i32, highest: u8, top_rank: u8) {
        let (score, best) = (self.score(), self.best());
        let theme_name = self.theme().name;
        let switchable = self.can_switch();
        // t only helps once a second theme is unlocked.
        let cyclable = self.cyclable();
        {
            self.screen.put(px, oy, "S T A R D U S T", bold(ACCENT));
            self.screen.put(px, oy + 2, "SCORE", fg(MUTED));
            self.screen.put(
                px + 7,
                oy + 2,
                &score.to_string(),
                Style {
                    bold: true,
                    ..Style::default()
                },
            );
            self.screen.put(px, oy + 3, "BEST", fg(MUTED));
            self.screen.put(
                px + 7,
                oy + 3,
                &best.to_string(),
                Style {
                    bold: true,
                    ..Style::default()
                },
            );
            self.screen.put(px, oy + 4, "THEME", fg(MUTED));
            self.screen
                .put(px + 7, oy + 4, theme_name, Style::default());
            if cyclable {
                let hint_x = px + 8 + text_width(theme_name) as i32;
                self.screen.put(hint_x, oy + 4, "(t)", fg(MUTED));
            }
            let board_name = if self.playing_tetris {
                tetris::NAME
            } else {
                self.game.mode().name
            };
            self.screen.put(px, oy + 5, "BOARD", fg(MUTED));
            self.screen
                .put(px + 7, oy + 5, board_name, Style::default());
            if switchable {
                let hint_x = px + 8 + text_width(board_name) as i32;
                self.screen.put(hint_x, oy + 5, "(b)", fg(MUTED));
            }
            self.screen.put(px, oy + 6, "Lowest to highest", fg(MUTED));
            for (i, tier) in self.theme().tiers_for(top_rank).enumerate() {
                let rank = i as u8 + 1;
                let row = oy + PANEL_TIERS_ROW + i as i32;
                let number = fg(if rank == highest { ACCENT } else { MUTED });
                self.screen.put(px, row, &format!("{rank:>2}"), number);
                self.screen.put(
                    px + 3,
                    row,
                    tier.glyph.encode_utf8(&mut [0; 4]),
                    Style::default(),
                );
                let name = Style {
                    fg: Some(if rank <= highest { BRIGHT } else { MUTED }),
                    bg: None,
                    bold: rank == highest,
                };
                // The panel has room for the whole name, unlike the tiles.
                self.screen.put(px + 6, row, tier.full_name, name);
            }
            let dust = format!("{POINTS_GLYPH} {}", self.unlocks.dust());
            let dust_row = oy + PANEL_DUST_ROW;
            self.screen.put(px, dust_row, &dust, bold(ACCENT));
            let name_x = px + text_width(&dust) as i32 + 1;
            self.screen
                .put(name_x, dust_row, tree::POINTS_NAME, fg(MUTED));
            self.screen
                .put(px, dust_row + 1, "u: theme tree", fg(MUTED));
        }
    }

    /// The compact layout's status line, in place of the panel.
    fn draw_status(&mut self, ox: i32, oy: i32, width: usize) {
        // The stardust takes the title's place, which has no room for both.
        let dust = format!("{POINTS_GLYPH} {}", self.unlocks.dust());
        self.screen.put(ox, oy, &dust, bold(ACCENT));
        let theme_x = ox + text_width(&dust) as i32 + 2;
        self.screen.put(theme_x, oy, self.theme().name, fg(MUTED));
        let status = format!("Score {}  Best {}", self.score(), self.best());
        let status_x = ox + width as i32 - status.len() as i32;
        self.screen.put(status_x, oy, &status, Style::default());
    }

    fn draw_chrome(&mut self, layout: &Layout) {
        let (ox, oy) = self.origin;
        let (bx, by) = self.board_origin(layout);
        let switchable = self.game.can_switch_theme();
        self.screen.clear();
        if layout.panel {
            let px = ox + layout.board_w() as i32 + 2;
            self.draw_panel(px, oy, self.game.highest(), self.game.mode().top_rank);
        } else {
            self.draw_status(ox, oy, layout.width);
        }
        let controls = match (switchable, layout.panel) {
            (false, _) => "Arrows/WASD/swipe: move n: new u: tree q: quit",
            (true, true) => "Arrows/WASD/swipe: move  n: new  t: theme  q: quit",
            (true, false) => "WASD:move n:new t:theme b:board u:tree q:quit",
        };
        let controls_x = ox + (layout.board_w() as i32 - controls.len() as i32) / 2;
        self.screen.put(
            controls_x,
            by + layout.board_h() as i32,
            controls,
            fg(MUTED),
        );
        self.screen
            .fill(bx, by, layout.board_w(), layout.board_h(), BOARD_BG);
        for cell in self.game.board.cells() {
            let (x, y) = self.cell_pos(layout, cell);
            if self.game.board.is_blocked(cell) {
                // A blocked cell is a shaded hole in the board.
                let shade = "░".repeat(layout.tile_w);
                for row in 0..layout.tile_h as i32 {
                    self.screen.put(x, y + row, &shade, BLOCKED);
                }
            } else {
                self.screen
                    .fill(x, y, layout.tile_w, layout.tile_h, EMPTY_BG);
            }
        }
    }

    fn draw_overlay(&mut self, layout: &Layout, lines: &[(String, Tone)]) {
        let (bx, by) = self.board_origin(layout);
        self.draw_overlay_in((bx, by, layout.board_w(), layout.board_h()), lines);
    }

    /// A message box centered on a rectangle (x, y, width, height).
    fn draw_overlay_in(&mut self, area: (i32, i32, usize, usize), lines: &[(String, Tone)]) {
        let (bx, by, board_w, board_h) = area;
        let widest = lines
            .iter()
            .map(|(text, _)| text_width(text))
            .max()
            .unwrap_or(0);
        let w = (board_w - 2).min(widest + 6) as i32;
        let h = lines.len() as i32 + 2;
        let x = bx + (board_w as i32 - w) / 2;
        let y = by + (board_h as i32 - h) / 2;
        self.screen.fill(x, y, w as usize, h as usize, OVERLAY_BG);
        for (i, (text, tone)) in lines.iter().enumerate() {
            let text_x = x + (w - text_width(text) as i32) / 2;
            let style = Style {
                fg: Some(match tone {
                    Tone::Strong => ACCENT,
                    Tone::Normal => BRIGHT,
                    Tone::Muted => MUTED,
                }),
                bg: Some(OVERLAY_BG),
                bold: *tone == Tone::Strong,
            };
            self.screen.put(text_x, y + 1 + i as i32, text, style);
        }
    }

    /// Paints the resting board.
    fn compose_board(&mut self, layout: &Layout) {
        self.draw_chrome(layout);
        for (r, c) in self.game.board.cells() {
            let rank = self.game.board[r][c];
            if rank != 0 {
                let position = self.cell_pos(layout, (r, c));
                self.draw_tile(layout, position, rank);
            }
        }
    }

    fn flush(&mut self) {
        terminal::write_out(&self.screen.render());
    }

    fn draw(&mut self) {
        let Some(layout) = self.layout else {
            let message = format!(
                "Enlarge the terminal to {}x{}",
                COMPACT.width, COMPACT.height
            );
            self.screen.clear();
            let x = self.size.0.saturating_sub(message.len()) as i32 / 2;
            self.screen
                .put(x, self.size.1 as i32 / 2, &message, Style::default());
            self.flush();
            return;
        };
        if self.playing_tetris {
            self.draw_tetris(&layout);
            self.flush();
            return;
        }
        self.compose_board(&layout);
        let (score, best) = (self.game.score, self.game.best);
        if self.tree.is_some() {
            let lines = self.tree_lines(layout.board_h() - 2);
            self.draw_overlay(&layout, &lines);
        } else if self.game.showing_win() {
            self.draw_overlay(
                &layout,
                &[
                    (self.game.theme().win_message.into(), Tone::Strong),
                    (format!("Score {score}"), Tone::Normal),
                    ("c: keep going".into(), Tone::Normal),
                    ("n: new game   q: quit".into(), Tone::Normal),
                    ("t: theme   b: board".into(), Tone::Normal),
                ],
            );
        } else if self.game.over() {
            self.draw_overlay(
                &layout,
                &[
                    ("No moves left".into(), Tone::Strong),
                    (format!("Score {score}   Best {best}"), Tone::Normal),
                    ("n: new game   q: quit".into(), Tone::Normal),
                    ("t: theme   b: board".into(), Tone::Normal),
                ],
            );
        }
        self.flush();
    }

    /// The theme tree overlay, at most `max_lines` long: every node, indented
    /// by its depth in the tree, with a hint about the chosen one. Long trees
    /// scroll to keep the chosen node in view.
    fn tree_lines(&self, max_lines: usize) -> Vec<(String, Tone)> {
        let cursor = self.tree.unwrap_or(0).min(TREE.len() - 1);
        let places = tree::layout();
        let current = tree::node_for_theme(self.theme_index());
        let dust = self.unlocks.dust();
        let cost = |node: usize| format!("{} {POINTS_GLYPH}", TREE[node].cost);
        let label_w = (0..TREE.len())
            .map(|node| 2 * places[node].0 + text_width(theme_name(node)))
            .max()
            .unwrap_or(0);
        let status_w = (0..TREE.len())
            .map(|node| text_width(&cost(node)))
            .chain([text_width("in use")])
            .max()
            .unwrap_or(0);
        let visible = max_lines
            .saturating_sub(TREE_EXTRA_LINES)
            .clamp(1, TREE.len());
        let first = cursor.saturating_sub(visible / 2).min(TREE.len() - visible);

        let mut lines = vec![
            (
                format!("Theme tree   {POINTS_GLYPH} {dust} {}", tree::POINTS_NAME),
                Tone::Strong,
            ),
            (more(first > 0, "above"), Tone::Muted),
        ];
        for (node, &(column, _)) in places.iter().enumerate().skip(first).take(visible) {
            let unlocked = self.unlocks.is_unlocked(node);
            let pointer = if node == cursor { ">" } else { " " };
            // + can be unlocked now, and ~ once this game ends.
            let affordable = self.unlocks.can_unlock(node);
            let mark = if unlocked {
                "✓"
            } else if affordable && self.can_unlock() {
                "+"
            } else if affordable {
                "~"
            } else {
                " "
            };
            let label = format!("{}{}", "  ".repeat(column), theme_name(node));
            let status = if Some(node) == current {
                "in use".to_string()
            } else if unlocked {
                String::new()
            } else {
                cost(node)
            };
            let text = format!(
                "{pointer} {mark} {} {}",
                pad_right(&label, label_w),
                pad_left(&status, status_w)
            );
            let tone = if node == cursor {
                Tone::Strong
            } else if unlocked || (affordable && self.can_unlock()) {
                Tone::Normal
            } else {
                Tone::Muted
            };
            lines.push((text, tone));
        }
        lines.push((more(first + visible < TREE.len(), "below"), Tone::Muted));
        lines.push((self.tree_hint(cursor), Tone::Normal));
        lines.push((TREE_KEYS.into(), Tone::Muted));
        lines
    }

    /// What Enter would do with a node, or why it can't.
    fn tree_hint(&self, node: usize) -> String {
        let name = theme_name(node);
        let cost = TREE[node].cost;
        let dust = self.unlocks.dust();
        if self.unlocks.is_unlocked(node) {
            let fits = tree::theme_of(node).is_some_and(|t| self.theme_fits(t));
            if self.just_unlocked == Some(node) {
                return if fits {
                    format!("Unlocked {name}! Enter: use it")
                } else {
                    format!("Unlocked {name}! Not for this board")
                };
            }
            if tree::node_for_theme(self.theme_index()) == Some(node) {
                format!("{name} is in use")
            } else if !fits {
                format!("{name} doesn't fit this board")
            } else if self.can_switch() {
                format!("Enter: use {name}")
            } else {
                "Themes change before the first move".into()
            }
        } else if let Some(missing) =
            tree::requirements(node).find(|&p| !self.unlocks.is_unlocked(p))
        {
            format!("Unlock {} first", theme_name(missing))
        } else if dust >= cost && !self.can_unlock() {
            "Unlock it when this game ends".into()
        } else if dust >= cost {
            format!("Enter: unlock {name} for {cost} {POINTS_GLYPH}")
        } else {
            format!("{} more {POINTS_GLYPH} needed", cost - dust)
        }
    }

    /// Unlocks the node if the game allows it now, or chooses its theme if
    /// it's unlocked and themes can change now.
    fn act_on_node(&mut self, node: usize) {
        if !self.unlocks.is_unlocked(node) {
            if self.unlock(node) {
                self.just_unlocked = Some(node);
                unlocks::save(&self.unlocks);
            }
            return;
        }
        self.just_unlocked = None;
        let Some(theme) = tree::theme_of(node) else {
            return;
        };
        if theme != self.theme_index() && self.can_switch() && self.theme_available(theme) {
            self.set_theme(theme);
        }
    }

    /// Handles input while the theme tree is open. Returns false when the
    /// game should exit.
    fn handle_tree(&mut self, cursor: usize, event: Event) -> bool {
        // The message about a node just unlocked lasts until anything else.
        if event != Event::Select {
            self.just_unlocked = None;
        }
        match event {
            Event::Quit => return false,
            Event::Tree => self.tree = None,
            Event::Move(Direction::Up) => self.tree = Some(cursor.saturating_sub(1)),
            Event::Move(Direction::Down) => self.tree = Some((cursor + 1).min(TREE.len() - 1)),
            Event::Select => self.act_on_node(cursor),
            Event::New | Event::Theme | Event::Board => {
                self.tree = None;
                return self.handle(event);
            }
            Event::Move(_)
            | Event::Continue
            | Event::Turn
            | Event::TurnBack
            | Event::Pause
            | Event::Press(..)
            | Event::Release(..) => {}
        }
        true
    }

    /// Shows a frame. Returns false if input arrived, which skips the animation.
    fn frame(&mut self, ms: u32) -> bool {
        self.flush();
        !terminal::input_ready(ms)
    }

    fn animate(&mut self, result: &MoveResult) {
        let Some(layout) = self.layout else { return };
        if self.queued {
            return;
        }
        for step in 1..=SLIDE_STEPS {
            let t = step as f32 / SLIDE_STEPS as f32;
            let t = 1.0 - (1.0 - t) * (1.0 - t); // Ease out.
            self.draw_chrome(&layout);
            for slide in &result.slides {
                let r = slide.from.0 as f32 + (slide.to.0 as f32 - slide.from.0 as f32) * t;
                let c = slide.from.1 as f32 + (slide.to.1 as f32 - slide.from.1 as f32) * t;
                let position = self.cell_xy(&layout, r, c);
                self.draw_tile(&layout, position, slide.rank);
            }
            if !self.frame(SLIDE_FRAME_MS) {
                return;
            }
        }
    }

    fn do_move(&mut self, direction: Direction) {
        if self.game.showing_win() || self.game.over() {
            return;
        }
        let best_before = self.game.best;
        let Some((result, _)) = self.game.try_move(direction) else {
            return;
        };
        if self.game.best != best_before {
            best::save(self.game.mode().id, self.game.best);
        }
        let earned = dust_for_move(&result);
        if earned > 0 {
            self.unlocks.earn(earned);
            unlocks::save(&self.unlocks);
        }
        self.animate(&result);
    }

    /// Returns false when the game should exit.
    fn handle(&mut self, event: Event) -> bool {
        if let Some(cursor) = self.tree {
            return self.handle_tree(cursor, event);
        }
        match event {
            Event::Quit => return false,
            Event::Theme => self.cycle_theme(),
            Event::Board => self.cycle_board(),
            Event::Tree => {
                // The tree opens mid-game too, so a falling piece pauses behind it.
                if self.playing_tetris {
                    self.tetris.set_paused(true);
                }
                self.tree = Some(tree::node_for_theme(self.theme_index()).unwrap_or(0));
            }
            _ if self.playing_tetris => self.handle_tetris(event),
            Event::New => self.game.reset(),
            Event::Select | Event::Turn | Event::TurnBack | Event::Pause => {}
            Event::Continue => {
                if self.game.showing_win() {
                    self.game.continued = true;
                }
            }
            Event::Move(direction) => self.do_move(direction),
            Event::Press(x, y) => self.press = Some((x, y)),
            Event::Release(x, y) => {
                if let Some((x0, y0)) = self.press.take()
                    && let Some(direction) = swipe_direction(x0, y0, x, y)
                {
                    self.do_move(direction);
                }
            }
        }
        true
    }

    /// Runs until the player quits, the terminal closes, or a signal arrives.
    pub fn run(&mut self) {
        let mut pending = Vec::new();
        let mut buffer = [0; 1024];
        let mut dirty = true;
        let mut idle_ms = 0;
        loop {
            if terminal::pending_signal().is_some() {
                return;
            }
            if self.check_size() {
                dirty = true;
            }
            if self.advance_tetris() {
                dirty = true;
            }
            if dirty {
                self.draw();
                dirty = false;
            }
            // Falling Tetris pieces need a steady clock. Otherwise the loop only
            // wakes to check the terminal's size.
            let wait = if self.tetris_running() {
                well::TICK_MS
            } else {
                100
            };
            if !terminal::input_ready(wait) {
                idle_ms += wait;
                if idle_ms >= 100 {
                    pending.clear(); // A lone Escape key; no sequence is coming.
                }
                continue;
            }
            idle_ms = 0;
            let count = match terminal::read_input(&mut buffer) {
                Ok(0) => return,
                Ok(count) => count,
                Err(error) if error.kind() == ErrorKind::Interrupted => continue,
                Err(_) => return,
            };
            pending.extend_from_slice(&buffer[..count]);
            let (events, rest) = parse_input(&pending);
            pending = rest;
            let total = events.len();
            for (i, event) in events.into_iter().enumerate() {
                self.queued = i + 1 < total;
                if !self.handle(event) {
                    return;
                }
                dirty = true;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layouts() {
        assert_eq!(choose_layout(80, 24, 4), Some(WIDE));
        assert_eq!(choose_layout(46, 30, 4), Some(COMPACT));
        assert_eq!(choose_layout(30, 30, 4), None);
        assert_eq!(choose_layout(80, 23, 4), None);
        assert_eq!(choose_layout(71, 24, 4), Some(WIDE));
        assert_eq!(choose_layout(70, 25, 4), Some(COMPACT));
        assert_eq!(choose_layout(46, 25, 4), Some(COMPACT));
        assert_eq!(choose_layout(45, 24, 4), None);
        assert_eq!(choose_layout(80, 24, 3), None);
        assert_eq!(choose_layout(80, 24, 7), None);
    }

    #[test]
    fn every_board_size_fits_the_same_screens() {
        for size in 4..=stardust_core::MAX_SIZE {
            let [wide, compact] = LAYOUTS[size - 4];
            assert_eq!((wide.size, compact.size), (size, size));
            assert!(wide.panel && !compact.panel);
            assert_eq!((wide.width, wide.height), (WIDE.width, WIDE.height));
            assert_eq!(
                (compact.width, compact.height),
                (COMPACT.width, COMPACT.height)
            );
            // The panel sits to the right, and the controls line under the board.
            assert!(wide.board_w() + 21 <= wide.width, "{size}");
            assert_eq!(wide.board_h() + 1, wide.height, "{size}");
            // The status line sits above, and the controls line under it.
            assert!(compact.board_w() <= compact.width, "{size}");
            assert_eq!(compact.board_h() + 2, compact.height, "{size}");
            assert_eq!(choose_layout(80, 24, size), Some(wide));
            assert_eq!(choose_layout(46, 25, size), Some(compact));
        }
    }

    #[test]
    fn the_panel_lists_every_tier() {
        let last_row = PANEL_TIERS_ROW as usize + stardust_core::MAX_RANK as usize - 1;
        assert!(last_row < WIDE.height);
    }

    #[test]
    fn the_panel_fits_every_full_tier_name() {
        for layout in LAYOUTS.iter().map(|[wide, _]| wide) {
            // Names start 6 columns into the panel, 2 past the board's edge.
            let room = layout.width - (layout.board_w() + 2 + 6);
            assert!(stardust_core::MAX_FULL_NAME_CHARS <= room);
            for theme in &THEMES {
                for tier in theme.tiers {
                    assert!(text_width(tier.full_name) <= room, "{}", tier.full_name);
                }
            }
        }
    }

    #[test]
    fn the_panel_shows_stardust_above_the_controls() {
        // The controls line is the last row.
        assert!(PANEL_DUST_ROW as usize + 1 < WIDE.height - 1);
        for layout in LAYOUTS.iter().map(|[wide, _]| wide) {
            let panel_w = layout.width - layout.board_w() - 2;
            let dust = format!("{POINTS_GLYPH} 999999 {}", tree::POINTS_NAME);
            assert!(text_width(&dust) <= panel_w);
            assert!(text_width("u: theme tree") <= panel_w);
        }
    }

    #[test]
    fn the_compact_status_line_fits() {
        let longest = THEMES.iter().map(|t| text_width(t.name)).max().unwrap();
        let dust = text_width(&format!("{POINTS_GLYPH} 999999"));
        let status = "Score 99999  Best 99999".len();
        assert!(dust + 2 + longest + 1 + status <= COMPACT.width);
    }

    fn app(unlocks: Unlocks) -> App {
        App::new(Game::new(1, 0), unlocks, Tetris::new(1, 0), false)
    }

    #[test]
    fn the_tree_overlay_fits_every_board() {
        let mut app = app(Unlocks::new());
        app.tree = Some(0);
        for layout in LAYOUTS.iter().flatten() {
            let lines = app.tree_lines(layout.board_h() - 2);
            assert!(lines.len() + 2 <= layout.board_h());
            for (text, _) in &lines {
                // draw_overlay leaves 3 columns each side, inside a 1-column margin.
                assert!(text_width(text) + 6 <= layout.board_w() - 2, "{text}");
            }
        }
        // A short screen scrolls the list but keeps the chosen node, and says
        // which way the rest is.
        let short = TREE_EXTRA_LINES + 3;
        for cursor in 0..TREE.len() {
            app.tree = Some(cursor);
            let lines = app.tree_lines(short);
            assert_eq!(lines.len(), short);
            let chosen = format!("{} ", theme_name(cursor));
            assert!(
                lines
                    .iter()
                    .any(|(text, _)| text.starts_with('>') && text.contains(&chosen)),
                "{cursor}"
            );
            assert_eq!(lines[1].0 == "more above", cursor > 1, "{cursor}");
            assert_eq!(
                lines[short - 3].0 == "more below",
                cursor + 2 < TREE.len(),
                "{cursor}"
            );
        }
    }

    #[test]
    fn the_tree_unlocks_then_chooses_and_t_cycles_unlocked_themes() {
        let mut app = app(Unlocks::new());
        // t does nothing while only the root is unlocked.
        assert!(app.handle(Event::Theme));
        assert_eq!(app.game.theme, 0);
        app.handle(Event::Tree);
        assert_eq!(app.tree, Some(0));
        app.handle(Event::Move(Direction::Down));
        let fusion = tree::node_index("fusion").unwrap();
        assert_eq!(app.tree, Some(fusion));
        // Too poor: nothing happens.
        app.handle(Event::Select);
        assert!(!app.unlocks.is_unlocked(fusion));
        assert!(app.tree_hint(fusion).contains("more"));
        app.unlocks.earn(TREE[fusion].cost);
        assert!(app.tree_hint(fusion).starts_with("Enter: unlock Fusion"));
        app.unlocks = {
            // Unlock without saving to the player's real home.
            let mut unlocks = app.unlocks.clone();
            assert!(unlocks.unlock(fusion));
            unlocks
        };
        assert_eq!(app.unlocks.dust(), 0);
        assert_eq!(app.tree_hint(fusion), "Enter: use Fusion");
        app.just_unlocked = Some(fusion);
        assert_eq!(app.tree_hint(fusion), "Unlocked Fusion! Enter: use it");
        // Moving on ends the message.
        app.handle(Event::Move(Direction::Up));
        app.handle(Event::Move(Direction::Down));
        assert_eq!(app.just_unlocked, None);
        assert_eq!(app.tree_hint(fusion), "Enter: use Fusion");
        // Left and right don't move tiles behind the overlay.
        let board = app.game.board;
        app.handle(Event::Move(Direction::Left));
        assert_eq!(app.game.board, board);
        app.handle(Event::Tree);
        assert_eq!(app.tree, None);
        let fusion_theme = stardust_core::theme_index("fusion").unwrap();
        assert!(app.game.cycle_theme(&app.unlocks));
        assert_eq!(app.game.theme, fusion_theme);
        assert!(app.game.cycle_theme(&app.unlocks));
        assert_eq!(app.game.theme, 0);
    }

    #[test]
    fn the_tree_unlocks_only_when_themes_can_switch() {
        let mut rich = Unlocks::new();
        rich.earn(u32::MAX / 2);
        let mut app = app(rich);
        let botany = tree::node_index("botany").unwrap();
        assert!(app.tree_hint(botany).starts_with("Enter: unlock Botany"));
        app.game.board = stardust_core::Board::from_rows([[1, 1, 0, 0], [0; 4], [0; 4], [0; 4]]);
        app.handle(Event::Move(Direction::Left));
        assert!(!app.can_unlock());
        assert_eq!(app.tree_hint(botany), "Unlock it when this game ends");
        // Enter does nothing, so nothing is spent or saved.
        let dust = app.unlocks.dust();
        app.act_on_node(botany);
        assert!(!app.unlocks.is_unlocked(botany));
        assert_eq!(app.unlocks.dust(), dust);
        app.tree = Some(botany);
        let line = app
            .tree_lines(40)
            .into_iter()
            .find(|(t, _)| t.contains("Botany"));
        assert!(line.unwrap().0.starts_with("> ~ "));
    }

    #[test]
    fn every_tree_hint_fits_every_board() {
        let narrowest = LAYOUTS
            .iter()
            .flatten()
            .map(|layout| layout.board_w())
            .min()
            .unwrap();
        let mut app = app(Unlocks::new());
        for node in 0..TREE.len() {
            let mut hints = vec![app.tree_hint(node)];
            app.just_unlocked = Some(node);
            app.unlocks.restore(node);
            hints.push(app.tree_hint(node));
            app.game.set_mode(&MODES[1], 0);
            hints.push(app.tree_hint(node));
            app.game.set_mode(&MODES[0], 0);
            app.just_unlocked = None;
            for hint in hints {
                assert!(text_width(&hint) + 6 <= narrowest - 2, "{hint}");
            }
        }
    }

    #[test]
    fn every_mode_has_layouts() {
        for mode in &MODES {
            assert!(choose_layout(80, 24, mode.size).is_some(), "{}", mode.id);
            assert!(choose_layout(46, 25, mode.size).is_some(), "{}", mode.id);
        }
    }

    #[test]
    fn tiles_look_square() {
        // Terminal cells are about twice as tall as wide.
        for layout in LAYOUTS.iter().flatten() {
            assert_eq!(layout.tile_w, 2 * layout.tile_h);
            assert_eq!(layout.gap_x, 2 * layout.gap_y);
            assert!(layout.tile_h >= 3, "room for the rank and glyph");
        }
    }

    #[test]
    fn controls_lines_fit_the_compact_width() {
        for text in [
            "WASD:move n:new t:theme b:board u:tree q:quit",
            "Arrows/WASD/swipe: move n: new u: tree q: quit",
        ] {
            assert!(text.len() <= COMPACT.width, "{text}");
        }
        assert!("Arrows/WASD/swipe: move  n: new  t: theme  q: quit".len() <= WIDE.board_w());
    }

    #[test]
    fn names_fit_on_tiles_that_show_them() {
        for layout in LAYOUTS.iter().flatten().filter(|l| l.shows_names()) {
            for theme in &stardust_core::THEMES {
                for tier in theme.tiers {
                    assert!(tier.name.len() <= layout.tile_w, "{}", tier.name);
                }
            }
        }
    }

    #[test]
    fn tiles_never_look_like_the_board() {
        for theme in &stardust_core::THEMES {
            for tier in theme.tiers {
                assert!(![BOARD_BG, EMPTY_BG].contains(&tier.bg), "{}", tier.name);
            }
        }
    }
}
