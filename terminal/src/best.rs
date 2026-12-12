//! The best score on each board, kept as a plain integer in `~/.stardust_best`
//! for the 4x4 board and `~/.stardust_best_<mode id>` for the others,
//! including Tetris (`~/.stardust_best_tetris`).

use std::fs;
use std::path::PathBuf;

use stardust_core::MODES;

fn file_name(id: &str) -> String {
    // The 4x4 board's file predates the other boards, so it keeps its name.
    if id == MODES[0].id {
        ".stardust_best".into()
    } else {
        format!(".stardust_best_{id}")
    }
}

fn path(id: &str) -> Option<PathBuf> {
    std::env::var_os("HOME").map(|home| PathBuf::from(home).join(file_name(id)))
}

/// The best score on the mode with this id.
pub fn load(id: &str) -> u32 {
    path(id)
        .and_then(|path| fs::read_to_string(path).ok())
        .and_then(|text| text.trim().parse().ok())
        .unwrap_or(0)
}

/// Failures are ignored: a lost best score should never interrupt the game.
pub fn save(id: &str, best: u32) {
    let Some(path) = path(id) else { return };
    let tmp = path.with_extension("tmp");
    if fs::write(&tmp, best.to_string()).is_ok() {
        let _ = fs::rename(&tmp, &path);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_first_board_keeps_the_original_file() {
        assert_eq!(file_name(MODES[0].id), ".stardust_best");
        for mode in &MODES[1..] {
            assert_eq!(file_name(mode.id), format!(".stardust_best_{}", mode.id));
        }
        assert_eq!(
            file_name(stardust_core::tetris::ID),
            ".stardust_best_tetris"
        );
    }
}
