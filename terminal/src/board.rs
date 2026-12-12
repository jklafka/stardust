//! The chosen board, kept in `~/.stardust_board` as the plain mode id. Tetris
//! counts as the board after the last of `MODES`, with id `tetris`.

use std::fs;
use std::path::PathBuf;

use stardust_core::{MODES, mode_index, tetris};

/// The board index that means Tetris.
pub const TETRIS: usize = MODES.len();

fn path() -> Option<PathBuf> {
    std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".stardust_board"))
}

/// A mode index from the file's text. Missing or unknown ids mean the default.
fn parse(text: &str) -> usize {
    let id = text.trim();
    if id == tetris::ID {
        return TETRIS;
    }
    mode_index(id).unwrap_or(0)
}

/// The id saved for a board index, or None if it's out of range.
fn id(index: usize) -> Option<&'static str> {
    if index == TETRIS {
        Some(tetris::ID)
    } else {
        MODES.get(index).map(|mode| mode.id)
    }
}

pub fn load() -> usize {
    path()
        .and_then(|path| fs::read_to_string(path).ok())
        .map_or(0, |text| parse(&text))
}

/// Failures are ignored: a lost board choice should never interrupt the game.
pub fn save(index: usize) {
    let Some(path) = path() else { return };
    let Some(id) = id(index) else {
        return;
    };
    let tmp = path.with_extension("tmp");
    if fs::write(&tmp, id).is_ok() {
        let _ = fs::rename(&tmp, &path);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_ids_and_falls_back_to_the_first_board() {
        assert_eq!(parse("4x4"), 0);
        assert_eq!(parse("5x5\n"), 1);
        assert_eq!(parse("6x6"), 2);
        assert_eq!(parse("5X5"), 0);
        assert_eq!(parse(""), 0);
        assert_eq!(parse("garbage"), 0);
        assert_eq!(parse("tetris\n"), TETRIS);
        assert_eq!(parse("Tetris"), 0);
    }

    #[test]
    fn ids_round_trip() {
        for index in 0..=TETRIS {
            assert_eq!(parse(id(index).unwrap()), index);
        }
        assert_eq!(id(TETRIS + 1), None);
    }
}
