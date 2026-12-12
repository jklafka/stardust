//! The theme tree's unlocks and stardust, kept in `~/.stardust_unlocks` in the
//! versioned text format of `Unlocks::to_text`.

use std::fs;
use std::path::PathBuf;

use stardust_core::tree::Unlocks;

fn path() -> Option<PathBuf> {
    std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".stardust_unlocks"))
}

/// A missing or invalid file means a new player: only the root unlocked and
/// no stardust.
pub fn load() -> Unlocks {
    path()
        .and_then(|path| fs::read_to_string(path).ok())
        .and_then(|text| Unlocks::from_text(&text))
        .unwrap_or_default()
}

/// Failures are ignored: lost unlocks should never interrupt the game.
pub fn save(unlocks: &Unlocks) {
    let Some(path) = path() else { return };
    let tmp = path.with_extension("tmp");
    if fs::write(&tmp, unlocks.to_text()).is_ok() {
        let _ = fs::rename(&tmp, &path);
    }
}
