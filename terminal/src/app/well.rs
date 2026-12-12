//! Tetris in the terminal: its layouts, drawing and input. Each cell of the
//! well is two columns wide, which fits a tier's double-width glyph exactly.

use super::{App, BOARD_BG, BRIGHT, EMPTY_BG, Layout, MUTED, Tone, bold, fg};
use crate::best;
use crate::input::{Event, swipe_direction};
use crate::screen::{Style, text_width};
use stardust_core::tetris::{self, Action, Piece};
use stardust_core::{Direction, MAX_RANK};

/// How often the loop wakes while pieces fall, in milliseconds.
pub const TICK_MS: u32 = 15;

/// Only `panel`, `width` and `height` matter here: `Geometry` places the rest.
const WIDE: Layout = Layout {
    size: tetris::WIDTH,
    tile_w: 2,
    tile_h: 1,
    gap_x: 0,
    gap_y: 0,
    pad_x: 0,
    pad_y: 0,
    ..super::WIDE
};

const COMPACT: Layout = Layout {
    panel: false,
    width: super::COMPACT.width,
    height: super::COMPACT.height,
    ..WIDE
};

/// Side columns, for hold and level on the left and the next pieces on the right.
const SIDE_WIDE: i32 = 12;
const SIDE_COMPACT: i32 = 11;
/// The well's width on screen, with a margin of 2 on each side.
const WELL_FRAME: i32 = tetris::WIDTH as i32 * 2 + 4;
/// The board region's height: the well with a row above and two below.
const REGION_H: i32 = tetris::HEIGHT as i32 + 3;

/// The roomiest Tetris layout that fits the terminal: the same sizes as the
/// merge game's, so switching boards never needs a bigger terminal.
pub fn choose_layout(width: usize, height: usize) -> Option<Layout> {
    [WIDE, COMPACT]
        .into_iter()
        .find(|layout| width >= layout.width && height >= layout.height)
}

/// Where everything goes, from the layout and the screen origin.
struct Geometry {
    /// The board region: side columns and the well, on the board color.
    x: i32,
    y: i32,
    w: i32,
    side: i32,
    well_x: i32,
    well_y: i32,
    right_x: i32,
}

impl Geometry {
    fn new(layout: &Layout, (ox, oy): (i32, i32)) -> Self {
        let side = if layout.panel {
            SIDE_WIDE
        } else {
            SIDE_COMPACT
        };
        // The compact layout has a status line above the board.
        let y = if layout.panel { oy } else { oy + 1 };
        Geometry {
            x: ox,
            y,
            w: 2 * side + WELL_FRAME,
            side,
            well_x: ox + side + 2,
            well_y: y + 1,
            right_x: ox + side + WELL_FRAME,
        }
    }

    fn area(&self) -> (i32, i32, usize, usize) {
        (self.x, self.y, self.w as usize, REGION_H as usize)
    }
}

/// What the screen shows of a Tetris game, to tell when it needs redrawing.
#[derive(PartialEq, Eq)]
pub struct Seen {
    piece: [(i32, i32); 4],
    held: Option<Piece>,
    next: Vec<Piece>,
    numbers: [u32; 4],
    flags: [bool; 5],
    theme: usize,
}

const WIDE_CONTROLS: [&str; 2] = [
    "Arrows: move/turn  Space: drop  c: hold  t: theme  b: board  u: tree",
    "Arrows: move/turn  z: back  Space: drop  c: hold  p: pause  q: quit",
];
const COMPACT_CONTROLS: [&str; 2] = [
    "Arrows Space:drop t:theme b:board u:tree",
    "z/x: turn Space: drop c: hold p: pause q: quit",
];

impl App {
    /// Pieces are falling, so time matters.
    pub(super) fn tetris_running(&self) -> bool {
        let game = &self.tetris;
        self.playing_tetris
            && game.started()
            && !game.paused()
            && !game.over()
            && !game.showing_win()
    }

    fn tetris_seen(&self) -> Seen {
        let game = &self.tetris;
        Seen {
            piece: game.piece_cells(),
            held: game.held(),
            next: game.preview().collect(),
            numbers: [game.score, game.lines, game.locks(), game.best],
            flags: [
                game.started(),
                game.paused(),
                game.over(),
                game.showing_win(),
                game.can_hold(),
            ],
            theme: game.theme,
        }
    }

    /// Lets Tetris's clock run. Returns true if the screen needs redrawing.
    pub(super) fn advance_tetris(&mut self) -> bool {
        let now = std::time::Instant::now();
        // A long gap, such as a suspended terminal, shouldn't drop pieces all at once.
        let ms = now.duration_since(self.last_tick).as_millis().min(100) as u32;
        self.last_tick = now;
        if !self.playing_tetris {
            return false;
        }
        let best = self.tetris.best;
        self.tetris.tick(ms);
        self.save_tetris_best(best);
        let seen = self.tetris_seen();
        let changed = self.tetris_seen.as_ref() != Some(&seen);
        self.tetris_seen = Some(seen);
        changed
    }

    fn save_tetris_best(&self, before: u32) {
        if self.tetris.best != before {
            best::save(tetris::ID, self.tetris.best);
        }
    }

    fn act(&mut self, action: Action) {
        let best = self.tetris.best;
        self.tetris.act(action);
        self.save_tetris_best(best);
    }

    pub(super) fn handle_tetris(&mut self, event: Event) {
        match event {
            Event::New => self.tetris.reset(),
            Event::Continue if self.tetris.showing_win() => self.tetris.continue_playing(),
            Event::Continue => self.act(Action::Hold),
            Event::Move(Direction::Left) => self.act(Action::Left),
            Event::Move(Direction::Right) => self.act(Action::Right),
            Event::Move(Direction::Down) => self.act(Action::SoftDrop),
            Event::Move(Direction::Up) | Event::Turn => self.act(Action::RotateClockwise),
            Event::TurnBack => self.act(Action::RotateCounterclockwise),
            Event::Select => self.act(Action::HardDrop),
            Event::Pause => {
                let paused = self.tetris.paused();
                self.tetris.set_paused(!paused);
            }
            Event::Press(x, y) => self.press = Some((x, y)),
            // A tap turns the piece, a sideways swipe moves it a column per
            // cell crossed, a swipe down drops it and a swipe up holds it.
            Event::Release(x, y) => {
                let Some((x0, y0)) = self.press.take() else {
                    return;
                };
                match swipe_direction(x0, y0, x, y) {
                    None => self.act(Action::RotateClockwise),
                    Some(Direction::Down) => self.act(Action::HardDrop),
                    Some(Direction::Up) => self.act(Action::Hold),
                    Some(direction) => {
                        let action = if direction == Direction::Left {
                            Action::Left
                        } else {
                            Action::Right
                        };
                        for _ in 0..((x - x0).abs() / 2).max(1) {
                            self.act(action);
                        }
                    }
                }
            }
            Event::Quit | Event::Theme | Event::Board | Event::Tree => {}
        }
    }

    /// A piece's block: the tier's glyph on the tier's color.
    fn draw_block(&mut self, x: i32, y: i32, piece: Piece) {
        let tier = &self.theme().tiers[piece.tier()];
        let style = Style {
            fg: Some(tier.fg),
            bg: Some(tier.bg),
            bold: false,
        };
        self.screen
            .put(x, y, tier.glyph.encode_utf8(&mut [0; 4]), style);
    }

    /// A piece on its own, centered in a side column, in two rows from `y`.
    fn draw_shape(&mut self, x: i32, y: i32, width: i32, piece: Piece, dim: bool) {
        let cells = piece.shape();
        let top = cells.iter().map(|&(r, _)| r).min().unwrap_or(0);
        let left = cells.iter().map(|&(_, c)| c).min().unwrap_or(0);
        let right = cells.iter().map(|&(_, c)| c).max().unwrap_or(0);
        let shape_w = (right - left + 1) as i32 * 2;
        let start = x + (width - shape_w) / 2;
        for (r, c) in cells {
            let (cx, cy) = (start + (c - left) as i32 * 2, y + (r - top) as i32);
            if dim {
                // A piece that can't be swapped in now is only outlined.
                let tier = &self.theme().tiers[piece.tier()];
                self.screen.put(cx, cy, "░░", fg(tier.bg));
            } else {
                self.draw_block(cx, cy, piece);
            }
        }
    }

    pub(super) fn draw_tetris(&mut self, layout: &Layout) {
        let (ox, oy) = self.origin;
        let g = Geometry::new(layout, (ox, oy));
        let level = self.tetris.level();
        let tier_index = tetris::level_tier(level);
        self.screen.clear();

        if layout.panel {
            let px = ox + g.w + 2;
            self.draw_panel(px, oy, tier_index as u8 + 1, MAX_RANK);
        } else {
            self.draw_status(ox, oy, layout.width);
        }
        let options = if layout.panel {
            WIDE_CONTROLS
        } else {
            COMPACT_CONTROLS
        };
        let controls = options[usize::from(!self.can_switch())];
        let controls_x = ox + (layout.width as i32 - controls.len() as i32) / 2;
        self.screen
            .put(controls_x, g.y + REGION_H, controls, fg(MUTED));

        // The board, the well and its settled blocks.
        self.screen
            .fill(g.x, g.y, g.w as usize, REGION_H as usize, BOARD_BG);
        let (width, height) = (tetris::WIDTH, tetris::HEIGHT);
        self.screen
            .fill(g.well_x, g.well_y, width * 2, height, EMPTY_BG);
        for r in 0..height {
            for c in 0..width {
                if let Some(piece) = self.tetris.cell(r, c) {
                    self.draw_block(g.well_x + c as i32 * 2, g.well_y + r as i32, piece);
                }
            }
        }

        // The ghost, then the falling piece. Rows above the well aren't shown.
        if !self.tetris.over() {
            let piece = self.tetris.piece();
            let cells = self.tetris.piece_cells();
            let ghost = fg(self.theme().tiers[piece.tier()].bg);
            let ghost = Style {
                bg: Some(EMPTY_BG),
                ..ghost
            };
            for (r, c) in self.tetris.ghost_cells() {
                if r >= 0 && !cells.contains(&(r, c)) {
                    self.screen.put(g.well_x + c * 2, g.well_y + r, "░░", ghost);
                }
            }
            for (r, c) in cells {
                if r >= 0 {
                    self.draw_block(g.well_x + c * 2, g.well_y + r, piece);
                }
            }
        }

        // Left: hold, then the level with its tier, then lines.
        let label = |text: &str, width: i32| (width - text_width(text) as i32) / 2;
        let (lx, top) = (g.x, g.y + 1);
        self.screen
            .put(lx + label("HOLD", g.side), top, "HOLD", fg(MUTED));
        if let Some(piece) = self.tetris.held() {
            let dim = !self.tetris.can_hold();
            self.draw_shape(lx, top + 2, g.side, piece, dim);
        }
        self.screen
            .put(lx + label("LEVEL", g.side), top + 6, "LEVEL", fg(MUTED));
        let number = level.to_string();
        self.screen
            .put(lx + label(&number, g.side), top + 7, &number, bold(BRIGHT));
        let tier = &self.theme().tiers[tier_index];
        let name: String = tier.name.chars().take(g.side as usize - 4).collect();
        let line_w = 3 + text_width(&name) as i32;
        let tier_x = lx + (g.side - line_w) / 2;
        let tier_style = Style {
            fg: Some(tier.fg),
            bg: Some(tier.bg),
            bold: false,
        };
        self.screen.put(
            tier_x,
            top + 8,
            tier.glyph.encode_utf8(&mut [0; 4]),
            tier_style,
        );
        self.screen
            .put(tier_x + 3, top + 8, &name, bold(super::ACCENT));
        self.screen
            .put(lx + label("LINES", g.side), top + 10, "LINES", fg(MUTED));
        let lines = self.tetris.lines.to_string();
        self.screen
            .put(lx + label(&lines, g.side), top + 11, &lines, bold(BRIGHT));

        // Right: the next pieces.
        self.screen
            .put(g.right_x + label("NEXT", g.side), top, "NEXT", fg(MUTED));
        let next: Vec<Piece> = self.tetris.preview().collect();
        for (i, piece) in next.into_iter().enumerate() {
            self.draw_shape(g.right_x, top + 2 + i as i32 * 3, g.side, piece, false);
        }

        let (score, best) = (self.score(), self.best());
        if self.tree.is_some() {
            let lines = self.tree_lines(REGION_H as usize - 2);
            self.draw_overlay_in(g.area(), &lines);
        } else if self.tetris.showing_win() {
            let lines = [
                (self.theme().win_message.into(), Tone::Strong),
                (format!("Score {score}"), Tone::Normal),
                ("c: keep going".into(), Tone::Normal),
                ("n: new game   q: quit".into(), Tone::Normal),
                ("t: theme   b: board".into(), Tone::Normal),
            ];
            self.draw_overlay_in(g.area(), &lines);
        } else if self.tetris.over() {
            let lines = [
                ("The well is full".into(), Tone::Strong),
                (format!("Score {score}   Best {best}"), Tone::Normal),
                ("n: new game   q: quit".into(), Tone::Normal),
                ("t: theme   b: board".into(), Tone::Normal),
            ];
            self.draw_overlay_in(g.area(), &lines);
        } else if self.tetris.paused() {
            let lines = [
                ("Paused".into(), Tone::Strong),
                ("p: resume".into(), Tone::Normal),
                ("n: new game   q: quit".into(), Tone::Normal),
            ];
            self.draw_overlay_in(g.area(), &lines);
        } else if !self.tetris.started() {
            let well = (g.well_x - 2, g.well_y, WELL_FRAME as usize, height);
            self.draw_overlay_in(well, &[("Press a key to start".into(), Tone::Normal)]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Three previews of two rows each, a row apart, fit under their label,
    // and the left column's hold, level and lines fit beside the well.
    const _: () = assert!(2 + 3 * 3 < REGION_H && 12 < REGION_H);

    #[test]
    fn the_tree_overlay_fits_the_tetris_board() {
        use stardust_core::tetris::Tetris;
        use stardust_core::tree::Unlocks;
        let game = stardust_core::Game::new(1, 0);
        let mut app = App::new(game, Unlocks::new(), Tetris::new(1, 0), true);
        app.tree = Some(0);
        for layout in [WIDE, COMPACT] {
            let (_, _, w, h) = Geometry::new(&layout, (0, 0)).area();
            let lines = app.tree_lines(h - 2);
            assert!(lines.len() + 2 <= h);
            for (text, _) in &lines {
                assert!(text_width(text) + 6 <= w - 2, "{text}");
            }
        }
    }

    #[test]
    fn layouts_match_the_merge_game() {
        assert_eq!(choose_layout(80, 24), Some(WIDE));
        assert_eq!(choose_layout(46, 25), Some(COMPACT));
        assert_eq!(choose_layout(45, 25), None);
        assert_eq!(choose_layout(70, 24), None);
    }

    #[test]
    fn everything_fits_its_layout() {
        for layout in [WIDE, COMPACT] {
            let g = Geometry::new(&layout, (0, 0));
            // The panel needs 21 columns beside the board, with a gap of 2.
            let panel = if layout.panel { 2 + 21 } else { 0 };
            assert!(g.w + panel <= layout.width as i32, "{layout:?}");
            // The controls line sits right under the board.
            assert!(g.y + REGION_H < layout.height as i32, "{layout:?}");
            // The widest piece, the I, fits a side column.
            assert!(4 * 2 <= g.side);
        }
        for controls in WIDE_CONTROLS {
            assert!(controls.len() <= WIDE.width, "{controls}");
        }
        for controls in COMPACT_CONTROLS {
            assert!(controls.len() <= COMPACT.width, "{controls}");
        }
    }
}
