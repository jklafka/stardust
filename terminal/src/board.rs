//! The chosen board, kept in `~/.stardust_board` as the plain mode id.

use std::fs;
use std::path::PathBuf;

use stardust_core::{MODES, mode_index};

fn path() -> Option<PathBuf> {
    std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".stardust_board"))
}

/// A mode index from the file's text. Missing or unknown ids mean the default.
fn parse(text: &str) -> usize {
    mode_index(text.trim()).unwrap_or(0)
}

pub fn load() -> usize {
    path()
        .and_then(|path| fs::read_to_string(path).ok())
        .map_or(0, |text| parse(&text))
}

/// Failures are ignored: a lost board choice should never interrupt the game.
pub fn save(index: usize) {
    let Some(path) = path() else { return };
    let Some(mode) = MODES.get(index) else {
        return;
    };
    let tmp = path.with_extension("tmp");
    if fs::write(&tmp, mode.id).is_ok() {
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
    }
}
