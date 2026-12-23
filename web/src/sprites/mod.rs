//! Pixel art for the themes the web version draws as sprites, in the style of
//! SNES-era sprites: 16x24 pixels and at most 15 colors plus transparency, as a
//! SNES sprite had. Only the web version draws these. The terminal's tiles are
//! too small, so it uses each tier's emoji instead.
//!
//! Each theme's sprites live in their own file. In each drawing, `.` is
//! transparent and every other character is a palette entry.

mod arabic;
mod botany;
mod chinese;
mod computing;
mod cryptography;
mod databases;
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

pub const WIDTH: usize = 16;
pub const HEIGHT: usize = 24;

pub struct Sprite {
    /// The tier this draws, so a test can catch sprites in the wrong order.
    #[cfg_attr(not(test), expect(dead_code))]
    pub name: &'static str,
    pub palette: &'static [(char, u32)],
    pub rows: [&'static str; HEIGHT],
}

impl Sprite {
    /// A pixel as 0xRRGGBB, or None if it's transparent or off the sprite.
    pub fn pixel(&self, x: usize, y: usize) -> Option<u32> {
        let wanted = *self.rows.get(y)?.as_bytes().get(x)? as char;
        self.palette
            .iter()
            .find(|(ch, _)| *ch == wanted)
            .map(|(_, rgb)| *rgb)
    }
}

/// Every theme drawn with sprites, by theme id. Each list is in tier order,
/// lowest first.
const THEMED: [(&str, &[Sprite]); 27] = [
    ("scale", &scale::SCALE),
    ("fantasy", &fantasy::FANTASY),
    ("minerals", &minerals::MINERALS),
    ("fusion", &fusion::FUSION),
    ("computing", &computing::COMPUTING),
    ("messages", &messages::MESSAGES),
    ("botany", &botany::BOTANY),
    ("fossils", &fossils::FOSSILS),
    ("hominins", &hominins::HOMININS),
    ("dynasties", &dynasties::DYNASTIES),
    ("scifi", &scifi::SCIFI),
    ("cryptography", &cryptography::CRYPTOGRAPHY),
    ("empires", &empires::EMPIRES),
    ("philosophers", &philosophers::PHILOSOPHERS),
    ("phonemes", &phonemes::PHONEMES),
    ("databases", &databases::DATABASES),
    ("revolution", &revolution::REVOLUTION),
    ("arabic", &arabic::ARABIC),
    ("greek", &greek::GREEK),
    ("indian", &indian::INDIAN),
    ("fantasy-works", &fantasy_works::FANTASY_WORKS),
    ("chinese", &chinese::CHINESE),
    ("scifi-works", &scifi_works::SCIFI_WORKS),
    ("logic", &logic::LOGIC),
    ("indo-european", &indo_european::INDO_EUROPEAN),
    ("theories", &theories::THEORIES),
    ("syntax", &syntax::SYNTAX),
];

/// A theme's sprites, or None if the theme is drawn with its glyphs.
pub fn for_theme(id: &str) -> Option<&'static [Sprite]> {
    THEMED
        .iter()
        .find(|(theme, _)| *theme == id)
        .map(|(_, sprites)| *sprites)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    fn every_sprite() -> impl Iterator<Item = &'static Sprite> {
        THEMED.iter().flat_map(|(_, sprites)| sprites.iter())
    }

    #[test]
    fn every_sprite_has_the_right_shape() {
        for sprite in every_sprite() {
            for row in &sprite.rows {
                assert_eq!(row.len(), WIDTH, "{}: {row}", sprite.name);
            }
        }
    }

    #[test]
    fn sprites_keep_to_their_palettes() {
        for sprite in every_sprite() {
            // SNES sprites had 15 colors plus transparency.
            assert!(sprite.palette.len() <= 15, "{}", sprite.name);
            let palette: HashSet<char> = sprite.palette.iter().map(|(ch, _)| *ch).collect();
            assert_eq!(palette.len(), sprite.palette.len(), "{}", sprite.name);
            assert!(!palette.contains(&'.'), "{}", sprite.name);

            let used: HashSet<char> = sprite.rows.iter().flat_map(|row| row.chars()).collect();
            for ch in used.iter().filter(|ch| **ch != '.') {
                assert!(palette.contains(ch), "{} uses {ch}", sprite.name);
            }
            for ch in &palette {
                assert!(used.contains(ch), "{} never uses {ch}", sprite.name);
            }
        }
    }

    #[test]
    fn themes_are_listed_once() {
        let ids: HashSet<&str> = THEMED.iter().map(|(id, _)| *id).collect();
        assert_eq!(ids.len(), THEMED.len());
        assert!(for_theme("scale").is_some());
        assert!(for_theme("fantasy").is_some());
        assert!(for_theme("notes").is_none()); // retired
        assert!(for_theme("minerals").is_some());
        assert!(for_theme("fusion").is_some());
        assert!(for_theme("computing").is_some());
        assert!(for_theme("messages").is_some());
        assert!(for_theme("botany").is_some());
        assert!(for_theme("fossils").is_some());
        assert!(for_theme("hominins").is_some());
        assert!(for_theme("dynasties").is_some());
        assert!(for_theme("scifi").is_some());
        assert!(for_theme("cryptography").is_some());
        assert!(for_theme("empires").is_some());
        assert!(for_theme("philosophers").is_some());
        assert!(for_theme("phonemes").is_some());
        assert!(for_theme("databases").is_some());
        assert!(for_theme("revolution").is_some());
        assert!(for_theme("arabic").is_some());
        assert!(for_theme("greek").is_some());
        assert!(for_theme("indian").is_some());
        assert!(for_theme("fantasy-works").is_some());
        assert!(for_theme("chinese").is_some());
        assert!(for_theme("scifi-works").is_some());
        assert!(for_theme("logic").is_some());
        assert!(for_theme("indo-european").is_some());
        assert!(for_theme("theories").is_some());
        assert!(for_theme("syntax").is_some());
        assert!(for_theme("nope").is_none());
    }

    #[test]
    fn pixels_read_from_the_drawing() {
        let bard = &fantasy::FANTASY[0];
        assert_eq!(bard.pixel(0, 0), None); // transparent
        assert_eq!(bard.pixel(10, 0), Some(0xe84838)); // feather
        assert_eq!(bard.pixel(WIDTH, 0), None);
        assert_eq!(bard.pixel(0, HEIGHT), None);
    }
}
