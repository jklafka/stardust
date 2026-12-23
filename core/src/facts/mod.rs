//! The facts about each theme's tiers, one file per theme, which the page
//! shows under the tier list so a theme can teach something.
//!
//! They aren't part of `Theme`, which keeps them out of the game's WebAssembly
//! file. `web/src/themes.rs` writes them to files the page loads when needed.

mod arabic;
mod botany;
mod chinese;
mod computing;
mod cryptography;
mod databases;
mod domestication;
mod dynasties;
mod empires;
mod fantasy;
mod fantasy_works;
mod fossils;
mod fusion;
mod greek;
mod hominins;
mod indian;
mod indo_european;
mod logic;
mod messages;
mod minerals;
mod philosophers;
mod phonemes;
mod revolution;
mod scale;
mod scifi;
mod scifi_works;
mod syntax;
mod theories;

/// Every theme's facts, by theme id: one true paragraph for each of its tiers,
/// in tier order.
const THEMED: [(&str, &[&str]); 28] = [
    ("scale", scale::FACTS),
    ("fantasy", fantasy::FACTS),
    ("minerals", minerals::FACTS),
    ("fusion", fusion::FACTS),
    ("computing", computing::FACTS),
    ("messages", messages::FACTS),
    ("botany", botany::FACTS),
    ("fossils", fossils::FACTS),
    ("hominins", hominins::FACTS),
    ("domestication", domestication::FACTS),
    ("dynasties", dynasties::FACTS),
    ("phonemes", phonemes::FACTS),
    ("databases", databases::FACTS),
    ("indo-european", indo_european::FACTS),
    ("theories", theories::FACTS),
    ("syntax", syntax::FACTS),
    ("philosophers", philosophers::FACTS),
    ("greek", greek::FACTS),
    ("revolution", revolution::FACTS),
    ("cryptography", cryptography::FACTS),
    ("empires", empires::FACTS),
    ("scifi", scifi::FACTS),
    ("chinese", chinese::FACTS),
    ("indian", indian::FACTS),
    ("logic", logic::FACTS),
    ("fantasy-works", fantasy_works::FACTS),
    ("arabic", arabic::FACTS),
    ("scifi-works", scifi_works::FACTS),
];

/// A theme's facts, or None if there's no such theme.
pub fn for_theme(id: &str) -> Option<&'static [&'static str]> {
    THEMED
        .iter()
        .find(|(theme, _)| *theme == id)
        .map(|(_, facts)| *facts)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{MAX_FACT_CHARS, THEMES};

    #[test]
    fn every_tier_of_every_theme_has_a_fact() {
        assert_eq!(THEMED.len(), THEMES.len());
        for theme in &THEMES {
            let facts = for_theme(theme.id).unwrap_or_else(|| panic!("{} has no facts", theme.id));
            assert_eq!(facts.len(), theme.tiers.len(), "{}", theme.id);
            for fact in facts {
                assert!(!fact.is_empty(), "{} has an empty fact", theme.id);
                assert!(fact.chars().count() <= MAX_FACT_CHARS, "{fact}");
                assert_eq!(fact.trim(), *fact, "{fact}");
            }
        }
        assert!(for_theme("nope").is_none());
    }
}
