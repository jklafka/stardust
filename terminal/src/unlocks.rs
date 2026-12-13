//! The theme tree's unlocks and stardust, kept in `~/.stardust_unlocks` in the
//! versioned text format of `Unlocks::to_text`.

use std::fs;
use std::path::PathBuf;

use stardust_core::tree::Unlocks;

fn path() -> Option<PathBuf> {
    std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".stardust_unlocks"))
}

/// A missing or invalid file means a new player: only the root unlocked and
/// no stardust. A file that loads differently from how it would be saved, as
/// when a retired theme's cost is refunded, is saved again at once, so the
/// refund happens only once.
pub fn load() -> Unlocks {
    let Some(text) = path().and_then(|path| fs::read_to_string(path).ok()) else {
        return Unlocks::default();
    };
    let Some(unlocks) = Unlocks::from_text(&text) else {
        return Unlocks::default();
    };
    if unlocks.to_text() != text {
        save(&unlocks);
    }
    unlocks
}

/// Failures are ignored: lost unlocks should never interrupt the game.
pub fn save(unlocks: &Unlocks) {
    let Some(path) = path() else { return };
    let tmp = path.with_extension("tmp");
    if fs::write(&tmp, unlocks.to_text()).is_ok() {
        let _ = fs::rename(&tmp, &path);
    }
}
