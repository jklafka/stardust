//! The theme tree. Themes are nodes that players unlock with stardust, which
//! they earn by merging tiles. A node can be unlocked once every node it
//! requires is, and only unlocked themes can be chosen. Only the root, the
//! default theme, is unlocked at first. Players unlock nodes only when the
//! game allows switching themes, through `Game::unlock` or `Tetris::unlock`.

use crate::{MoveResult, THEMES, theme_index, tile_value};

/// What the points are called, and the glyph shown with them.
pub const POINTS_NAME: &str = "stardust";
pub const POINTS_GLYPH: char = '✨';

/// A group of related themes. The web version labels each branch's rows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Branch {
    Science,
    Life,
    History,
    Fiction,
    Technology,
    Language,
    Philosophy,
}

impl Branch {
    pub fn name(self) -> &'static str {
        match self {
            Branch::Science => "Science",
            Branch::Life => "Life",
            Branch::History => "History",
            Branch::Fiction => "Fiction",
            Branch::Technology => "Technology",
            Branch::Language => "Language",
            Branch::Philosophy => "Philosophy",
        }
    }
}

pub struct Node {
    /// The id of a theme in `THEMES`.
    pub theme: &'static str,
    pub branch: Branch,
    /// Stardust spent to unlock it.
    pub cost: u32,
    /// Theme ids of the nodes that must be unlocked first.
    pub requires: &'static [&'static str],
}

const fn node(
    theme: &'static str,
    branch: Branch,
    cost: u32,
    requires: &'static [&'static str],
) -> Node {
    Node {
        theme,
        branch,
        cost,
        requires,
    }
}

// The first unlock takes about one decent 4x4 game, and each step deeper costs
// more. See `dust_for_move`.
const STEP_1: u32 = 100;
const STEP_2: u32 = 250;
const STEP_3: u32 = 500;
const STEP_4: u32 = 1000;

use Branch::*;

/// Every node. The first is the root: free and unlocked from the start. Nodes
/// come after the nodes they require, and each branch's nodes sit together, so
/// the web version can draw the tree in this order. Adding a theme to the tree
/// is one line here.
pub const TREE: &[Node] = &[
    node("scale", Science, 0, &[]),
    node("fusion", Science, STEP_1, &["scale"]),
    node("minerals", Science, STEP_2, &["fusion"]),
    node("cryptography", Science, STEP_3, &["minerals"]),
    node("botany", Life, STEP_1, &["scale"]),
    node("fossils", Life, STEP_2, &["botany"]),
    node("dynasties", History, STEP_1, &["scale"]),
    node("empires", History, STEP_2, &["dynasties"]),
    node("revolution", History, STEP_3, &["empires"]),
    node("fantasy", Fiction, STEP_1, &["scale"]),
    node("scifi", Fiction, STEP_2, &["fantasy"]),
    node("scifi-works", Fiction, STEP_3, &["scifi"]),
    node("fantasy-works", Fiction, STEP_2, &["fantasy"]),
    node("computing", Technology, STEP_1, &["scale"]),
    node("databases", Technology, STEP_2, &["computing"]),
    node("phonemes", Language, STEP_1, &["scale"]),
    node("indo-european", Language, STEP_2, &["phonemes"]),
    node("theories", Language, STEP_3, &["indo-european"]),
    node("syntax", Language, STEP_2, &["phonemes"]),
    node("messages", Language, STEP_1, &["scale"]),
    node("greek", Philosophy, STEP_1, &["scale"]),
    node("arabic", Philosophy, STEP_2, &["greek"]),
    node("philosophers", Philosophy, STEP_3, &["arabic"]),
    node("logic", Philosophy, STEP_4, &["philosophers"]),
    node("chinese", Philosophy, STEP_2, &["greek"]),
    node("indian", Philosophy, STEP_2, &["greek"]),
];

/// A theme that has left the tree. Players who had unlocked it get its cost
/// back when their unlocks load.
pub struct Retired {
    /// The theme id it had in `TREE`.
    pub theme: &'static str,
    /// What it cost to unlock.
    pub cost: u32,
}

/// Every retired node. Retiring a theme from the tree is one line here.
pub const RETIRED: &[Retired] = &[Retired {
    theme: "notes",
    cost: STEP_1,
}];

/// The index into `RETIRED` of a retired theme id.
pub fn retired_index(theme: &str) -> Option<usize> {
    RETIRED.iter().position(|retired| retired.theme == theme)
}

/// The index into `TREE` of the node for a theme id.
pub fn node_index(theme: &str) -> Option<usize> {
    TREE.iter().position(|node| node.theme == theme)
}

/// The index into `TREE` of the node for a theme, by its index in `THEMES`.
pub fn node_for_theme(theme: usize) -> Option<usize> {
    node_index(THEMES.get(theme)?.id)
}

/// The index into `THEMES` of a node's theme.
pub fn theme_of(node: usize) -> Option<usize> {
    theme_index(TREE.get(node)?.theme)
}

/// Indexes into `TREE` of the nodes a node requires.
pub fn requirements(node: usize) -> impl Iterator<Item = usize> {
    TREE.get(node)
        .map_or(&[][..], |n| n.requires)
        .iter()
        .filter_map(|id| node_index(id))
}

/// Stardust earned for a move: each merge that makes a tile of rank 6 or
/// higher earns 1, doubling with each rank above that (rank 11 earns 32).
/// That's a 32nd of the points those merges score, so a decent 4x4 game earns
/// about 100 and reaching the top tile about twice that.
pub fn dust_for_move(result: &MoveResult) -> u32 {
    result
        .merged
        .iter()
        .map(|&(r, c)| tile_value(result.board[r][c]) / 32)
        .sum()
}

/// Where each node sits when the tree is drawn: (column, row). The column is
/// how many steps it is from the root. A node shares the row of the first
/// node it requires if it's the first to continue that row, and otherwise
/// starts a new row, so each row reads left to right like a branch.
pub fn layout() -> Vec<(usize, usize)> {
    let mut places: Vec<(usize, usize)> = Vec::with_capacity(TREE.len());
    let mut rows = 0;
    for index in 0..TREE.len() {
        let parents: Vec<usize> = requirements(index).filter(|&p| p < index).collect();
        let column = parents.iter().map(|&p| places[p].0 + 1).max().unwrap_or(0);
        // The first requirement's row continues only if it ends at that node.
        let continued = parents
            .first()
            .map(|&p| places[p])
            .filter(|&(end, row)| places.iter().all(|&(c, r)| r != row || c <= end))
            .map(|(_, row)| row);
        let row = continued.unwrap_or_else(|| {
            rows += 1;
            rows - 1
        });
        places.push((column, row));
    }
    places
}

/// Which nodes a player has unlocked, and the stardust they have to spend.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unlocks {
    dust: u32,
    /// One per node in `TREE`.
    unlocked: Vec<bool>,
    /// Every theme counts as unlocked, even ones outside the tree. Only tests
    /// with themes of their own set it.
    every_theme: bool,
}

impl Default for Unlocks {
    fn default() -> Self {
        Self::new()
    }
}

/// The first line of the text format, with its version.
const TEXT_HEADER: &str = "stardust-unlocks 1";

impl Unlocks {
    /// A new player: only the root unlocked, and no stardust.
    pub fn new() -> Self {
        let mut unlocked = vec![false; TREE.len()];
        unlocked[0] = true;
        Unlocks {
            dust: 0,
            unlocked,
            every_theme: false,
        }
    }

    /// Unlocks every theme, including test themes outside the tree.
    #[cfg(test)]
    pub(crate) fn every_theme() -> Self {
        Unlocks {
            every_theme: true,
            ..Self::new()
        }
    }

    /// A saved state: the stardust and the theme ids unlocked. A retired
    /// theme's cost is refunded, once however often it's listed, and other
    /// unknown ids are skipped. The root is always unlocked. Unlocks are kept
    /// by id, so a node stays unlocked even if what it requires changes.
    pub fn from_parts<'a>(dust: u32, ids: impl IntoIterator<Item = &'a str>) -> Self {
        let mut unlocks = Self::new();
        unlocks.dust = dust;
        // A set, so an id listed twice counts once.
        let ids: std::collections::BTreeSet<&str> = ids.into_iter().collect();
        for id in ids {
            if let Some(node) = node_index(id) {
                unlocks.restore(node);
            } else if let Some(retired) = retired_index(id) {
                unlocks.refund(retired);
            }
        }
        unlocks
    }

    /// Gives back a retired node's cost, by its index in `RETIRED`, when
    /// loading a save that had it unlocked. The save must then be rewritten,
    /// which drops the retired id, so the refund happens once. Returns false
    /// if there's no such retired node.
    pub fn refund(&mut self, retired: usize) -> bool {
        match RETIRED.get(retired) {
            Some(retired) => {
                self.earn(retired.cost);
                true
            }
            None => false,
        }
    }

    /// Marks a node unlocked without spending anything, when loading a save.
    /// Returns false if there's no such node.
    pub fn restore(&mut self, node: usize) -> bool {
        match self.unlocked.get_mut(node) {
            Some(unlocked) => {
                *unlocked = true;
                true
            }
            None => false,
        }
    }

    pub fn dust(&self) -> u32 {
        self.dust
    }

    pub fn earn(&mut self, amount: u32) {
        self.dust = self.dust.saturating_add(amount);
    }

    /// Whether a node, by its index in `TREE`, is unlocked.
    pub fn is_unlocked(&self, node: usize) -> bool {
        self.unlocked.get(node).copied().unwrap_or(false)
    }

    /// Whether the theme with this id is unlocked. Themes outside the tree
    /// never are.
    pub fn theme_unlocked(&self, id: &str) -> bool {
        self.every_theme || node_index(id).is_some_and(|node| self.is_unlocked(node))
    }

    /// The theme ids unlocked, in tree order.
    pub fn unlocked_ids(&self) -> impl Iterator<Item = &'static str> + '_ {
        TREE.iter()
            .zip(&self.unlocked)
            .filter(|(_, unlocked)| **unlocked)
            .map(|(node, _)| node.theme)
    }

    /// Whether every node this one requires is unlocked.
    pub fn is_available(&self, node: usize) -> bool {
        node < TREE.len() && requirements(node).all(|p| self.is_unlocked(p))
    }

    /// Whether a locked node can be unlocked now: everything it requires is
    /// unlocked, and there's enough stardust.
    pub fn can_unlock(&self, node: usize) -> bool {
        self.is_available(node) && !self.is_unlocked(node) && self.dust >= TREE[node].cost
    }

    /// Unlocks a node and spends its cost, if it can be unlocked. Returns
    /// whether it was. This doesn't ask the game: a player's unlock goes
    /// through `Game::unlock` or `Tetris::unlock`, which also check that
    /// unlocking is allowed now.
    pub fn unlock(&mut self, node: usize) -> bool {
        if !self.can_unlock(node) {
            return false;
        }
        self.dust -= TREE[node].cost;
        self.unlocked[node] = true;
        true
    }

    /// The cheapest node that can be unlocked now, the first in the tree on a
    /// tie.
    pub fn cheapest_affordable(&self) -> Option<usize> {
        (0..TREE.len())
            .filter(|&node| self.can_unlock(node))
            .min_by_key(|&node| TREE[node].cost)
    }

    /// The terminal's save format: a version line, the stardust, then the
    /// unlocked theme ids separated by spaces.
    pub fn to_text(&self) -> String {
        let ids: Vec<&str> = self.unlocked_ids().collect();
        format!("{TEXT_HEADER}\n{}\n{}\n", self.dust, ids.join(" "))
    }

    /// Reads `to_text`'s format. Returns None if it's malformed or another
    /// version, so the caller can start fresh.
    pub fn from_text(text: &str) -> Option<Self> {
        let mut lines = text.lines();
        if lines.next()?.trim() != TEXT_HEADER {
            return None;
        }
        let dust = lines.next()?.trim().parse().ok()?;
        let ids = lines.next().unwrap_or("");
        if lines.any(|line| !line.trim().is_empty()) {
            return None;
        }
        Some(Self::from_parts(dust, ids.split_whitespace()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Board, Direction, slide};
    use std::collections::HashSet;

    #[test]
    fn every_node_is_a_theme_and_every_theme_a_node_once() {
        for node in TREE {
            assert!(theme_index(node.theme).is_some(), "{}", node.theme);
        }
        let ids: HashSet<_> = TREE.iter().map(|n| n.theme).collect();
        assert_eq!(ids.len(), TREE.len(), "a theme is in the tree twice");
        for theme in &THEMES {
            assert!(ids.contains(theme.id), "{} is not in the tree", theme.id);
        }
    }

    #[test]
    fn the_root_is_the_default_theme_free_and_unlocked() {
        assert_eq!(TREE[0].theme, THEMES[0].id);
        assert_eq!(TREE[0].cost, 0);
        assert!(TREE[0].requires.is_empty());
        let unlocks = Unlocks::new();
        assert_eq!(unlocks.dust(), 0);
        assert!(unlocks.is_unlocked(0));
        assert!(unlocks.theme_unlocked("scale"));
        assert_eq!(unlocks.unlocked_ids().collect::<Vec<_>>(), ["scale"]);
    }

    #[test]
    fn nodes_require_earlier_known_nodes_so_there_are_no_cycles() {
        for (index, node) in TREE.iter().enumerate().skip(1) {
            assert!(!node.requires.is_empty(), "{} needs a parent", node.theme);
            assert!(node.cost > 0, "{} should cost something", node.theme);
            for id in node.requires {
                let parent = node_index(id).unwrap_or_else(|| panic!("unknown {id}"));
                assert!(parent < index, "{} must come after {id}", node.theme);
                assert!(node.cost >= TREE[parent].cost);
            }
        }
    }

    #[test]
    fn every_node_is_reachable_from_the_root() {
        // Unlock whatever is available, with plenty of stardust, until nothing changes.
        let mut unlocks = Unlocks::new();
        unlocks.earn(u32::MAX);
        while let Some(node) = (0..TREE.len()).find(|&n| unlocks.can_unlock(n)) {
            assert!(unlocks.unlock(node));
        }
        assert!((0..TREE.len()).all(|n| unlocks.is_unlocked(n)));
    }

    #[test]
    fn unlocking_needs_requirements_and_stardust_and_never_overspends() {
        let fusion = node_index("fusion").unwrap();
        let minerals = node_index("minerals").unwrap();
        let mut unlocks = Unlocks::new();
        assert!(!unlocks.can_unlock(fusion));
        assert!(!unlocks.unlock(fusion));
        unlocks.earn(TREE[fusion].cost - 1);
        assert!(!unlocks.unlock(fusion));
        assert_eq!(unlocks.dust(), TREE[fusion].cost - 1);
        unlocks.earn(1 + TREE[minerals].cost);
        // Minerals needs Fusion first, whatever the balance.
        assert!(!unlocks.unlock(minerals));
        assert!(unlocks.unlock(fusion));
        assert_eq!(unlocks.dust(), TREE[minerals].cost);
        assert!(!unlocks.unlock(fusion), "already unlocked");
        assert!(unlocks.unlock(minerals));
        assert_eq!(unlocks.dust(), 0);
        assert!(!unlocks.unlock(0));
        assert!(!unlocks.unlock(TREE.len()));
        // With no stardust left, only free nodes could unlock, and none is left.
        assert!((0..TREE.len()).all(|node| !unlocks.unlock(node)));
        assert_eq!(unlocks.dust(), 0);
        unlocks.earn(u32::MAX);
        unlocks.earn(5);
        assert_eq!(unlocks.dust(), u32::MAX);
    }

    #[test]
    fn cheapest_affordable_prefers_low_costs_then_tree_order() {
        let mut unlocks = Unlocks::new();
        assert_eq!(unlocks.cheapest_affordable(), None);
        unlocks.earn(STEP_2);
        assert_eq!(unlocks.cheapest_affordable(), node_index("fusion"));
        unlocks.unlock(node_index("fusion").unwrap());
        assert_eq!(unlocks.cheapest_affordable(), node_index("botany"));
    }

    #[test]
    fn themes_outside_the_tree_are_never_unlocked() {
        let mut unlocks = Unlocks::new();
        unlocks.earn(u32::MAX);
        while let Some(node) = unlocks.cheapest_affordable() {
            unlocks.unlock(node);
        }
        for theme in &THEMES {
            assert!(unlocks.theme_unlocked(theme.id));
        }
        assert!(!unlocks.theme_unlocked("plants"));
    }

    #[test]
    fn text_round_trips_and_bad_text_is_rejected() {
        let mut unlocks = Unlocks::new();
        unlocks.earn(400);
        unlocks.unlock(node_index("botany").unwrap());
        let text = unlocks.to_text();
        assert_eq!(text, "stardust-unlocks 1\n300\nscale botany\n");
        assert_eq!(Unlocks::from_text(&text), Some(unlocks));
        assert_eq!(
            Unlocks::from_text("stardust-unlocks 1\n0\n"),
            Some(Unlocks::new())
        );
        // Unknown ids are skipped, and the root is always unlocked.
        let loaded = Unlocks::from_text("stardust-unlocks 1\n7\nfantasy gone\n").unwrap();
        assert_eq!(loaded.dust(), 7);
        assert_eq!(
            loaded.unlocked_ids().collect::<Vec<_>>(),
            ["scale", "fantasy"]
        );
        for bad in [
            "",
            "garbage",
            "stardust-unlocks 2\n0\nscale\n",
            "stardust-unlocks 1\n-4\nscale\n",
            "stardust-unlocks 1\nlots\nscale\n",
            "stardust-unlocks 1\n99999999999\n",
            "stardust-unlocks 1\n0\nscale\nextra\n",
        ] {
            assert_eq!(Unlocks::from_text(bad), None, "{bad:?}");
        }
    }

    #[test]
    fn retired_nodes_are_out_of_the_tree_and_were_never_free() {
        for (index, retired) in RETIRED.iter().enumerate() {
            assert_eq!(node_index(retired.theme), None, "{}", retired.theme);
            assert_eq!(theme_index(retired.theme), None, "{}", retired.theme);
            assert_eq!(retired_index(retired.theme), Some(index));
            assert!(retired.cost > 0, "{}", retired.theme);
        }
        assert_eq!(retired_index("notes"), Some(0));
        assert_eq!(retired_index("scale"), None);
    }

    #[test]
    fn a_retired_unlock_is_refunded_once_and_dropped_from_the_save() {
        let loaded = Unlocks::from_text("stardust-unlocks 1\n7\nscale notes fusion\n").unwrap();
        assert_eq!(loaded.dust(), 7 + 100);
        assert_eq!(
            loaded.unlocked_ids().collect::<Vec<_>>(),
            ["scale", "fusion"]
        );
        // Saving drops the retired id, so loading again refunds nothing more.
        let text = loaded.to_text();
        assert_eq!(text, "stardust-unlocks 1\n107\nscale fusion\n");
        assert_eq!(Unlocks::from_text(&text), Some(loaded));
        // A save that lists it twice is still refunded once.
        let twice = Unlocks::from_parts(0, ["notes", "notes"]);
        assert_eq!(twice.dust(), 100);
        // The refund can't overflow.
        assert_eq!(Unlocks::from_parts(u32::MAX, ["notes"]).dust(), u32::MAX);
        let mut unlocks = Unlocks::new();
        assert!(unlocks.refund(0));
        assert!(!unlocks.refund(RETIRED.len()));
        assert_eq!(unlocks.dust(), RETIRED[0].cost);
    }

    #[test]
    fn unlocks_are_kept_by_id_whatever_they_require_now() {
        // Theories needs Indo-Euro and Phonemes, but a save from before a
        // change to the tree keeps it unlocked on its own.
        let theories = node_index("theories").unwrap();
        assert!(requirements(theories).count() > 0);
        let loaded = Unlocks::from_text("stardust-unlocks 1\n0\nscale theories\n").unwrap();
        assert!(loaded.is_unlocked(theories));
        assert!(!loaded.is_available(theories));
        assert!(loaded.theme_unlocked("theories"));
        assert_eq!(
            Unlocks::from_text(&loaded.to_text()),
            Some(loaded.clone()),
            "and it stays unlocked when saved again"
        );
        // Fantasy needed Notes, which is retired. It stays unlocked too.
        let old = Unlocks::from_text("stardust-unlocks 1\n0\nscale notes fantasy\n").unwrap();
        assert!(old.theme_unlocked("fantasy"));
        assert_eq!(old.dust(), 100);
    }

    #[test]
    fn stardust_comes_from_merges_of_rank_six_and_up() {
        let board = Board::from_rows([[5, 5, 6, 6], [10, 10, 1, 1], [0; 4], [0; 4]]);
        let result = slide(&board, Direction::Left, 11);
        // Rank 6 earns 1, rank 7 earns 2, rank 11 earns 32 and rank 2 nothing.
        assert_eq!(dust_for_move(&result), 1 + 2 + 32);
        let quiet = slide(
            &Board::from_rows([[1, 1, 4, 4], [0; 4], [0; 4], [0; 4]]),
            Direction::Left,
            11,
        );
        assert_eq!(dust_for_move(&quiet), 0);
    }

    #[test]
    fn layout_gives_every_node_its_own_place_right_of_its_requirements() {
        let places = layout();
        assert_eq!(places.len(), TREE.len());
        assert_eq!(places[0], (0, 0));
        let unique: HashSet<_> = places.iter().collect();
        assert_eq!(unique.len(), places.len());
        for (index, &(column, _)) in places.iter().enumerate() {
            for parent in requirements(index) {
                assert!(places[parent].0 < column);
            }
        }
        // The branches named in the design, one row each.
        let place = |id: &str| places[node_index(id).unwrap()];
        assert_eq!(place("fusion"), (1, 0));
        assert_eq!(place("minerals"), (2, 0));
        assert_eq!(place("cryptography"), (3, 0));
        assert_eq!(place("botany"), (1, 1));
        assert_eq!(place("fossils"), (2, 1));
        assert_eq!(place("dynasties"), (1, 2));
        assert_eq!(place("empires"), (2, 2));
        assert_eq!(place("revolution"), (3, 2));
        assert_eq!(place("fantasy"), (1, 3));
        assert_eq!(place("scifi"), (2, 3));
        assert_eq!(place("scifi-works"), (3, 3));
        assert_eq!(place("fantasy-works"), (2, 4));
        assert_eq!(place("computing"), (1, 5));
        assert_eq!(place("databases"), (2, 5));
        assert_eq!(place("phonemes"), (1, 6));
        assert_eq!(place("indo-european"), (2, 6));
        assert_eq!(place("theories"), (3, 6));
        assert_eq!(place("syntax"), (2, 7));
        assert_eq!(place("messages"), (1, 8));
        assert_eq!(place("greek"), (1, 9));
        assert_eq!(place("arabic"), (2, 9));
        assert_eq!(place("philosophers"), (3, 9));
        assert_eq!(place("logic"), (4, 9));
        assert_eq!(place("chinese"), (2, 10));
        assert_eq!(place("indian"), (2, 11));
    }
}
