//! Writes each theme's facts and pictures to files the page loads only when it
//! needs them, so they aren't part of the game's WebAssembly file.
//! `web/build.sh` runs this. `readThemeFile` and `readTopTiles` in
//! `web/www/app.js` are the other side of the format, so change them together.
//!
//! - `<theme id>.json`: `{"tiers":[{"name","fact","sprite","label"}]}`, every
//!   tier in order, lowest first.
//! - `top-tiles.json`: `{"<theme id>":{"name","sprite","label"}}`, each theme's
//!   top tile, for the theme tree.
//!
//! A sprite is `{"palette":{"K":"1c1424"},"rows":["..KK.."]}`, and characters
//! that aren't in the palette are transparent. A tier has a sprite or a label,
//! and with neither the page draws its glyph. Names let the page check that a
//! file describes the tiers it knows, since an open page can outlive a release.

mod labels;
mod sprites;

use std::path::Path;
use std::{env, fs, io};

use sprites::Sprite;
use stardust_core::{THEMES, Theme, facts};

/// The file with every theme's top tile, which no theme's id may match.
const TOP_TILES: &str = "top-tiles";

fn main() -> io::Result<()> {
    let folder = env::args_os().nth(1).expect("usage: themes <folder>");
    let folder = Path::new(&folder);
    fs::create_dir_all(folder)?;
    for theme in &THEMES {
        fs::write(
            folder.join(format!("{}.json", theme.id)),
            theme_json(theme) + "\n",
        )?;
    }
    fs::write(
        folder.join(format!("{TOP_TILES}.json")),
        top_tiles_json() + "\n",
    )
}

fn theme_json(theme: &Theme) -> String {
    let facts = facts::for_theme(theme.id).unwrap_or_default();
    let tiers = (0..theme.tiers.len()).map(|tier| {
        let mut fields = picture_fields(theme, tier);
        if let Some(fact) = facts.get(tier) {
            fields.insert(1, ("fact", string(fact)));
        }
        object(fields)
    });
    object([("tiers", array(tiers))])
}

fn top_tiles_json() -> String {
    object(THEMES.iter().map(|theme| {
        let top = theme.tiers.len() - 1;
        (theme.id, object(picture_fields(theme, top)))
    }))
}

/// A tier's name, then its sprite or label if it has one.
fn picture_fields(theme: &Theme, tier: usize) -> Vec<(&'static str, String)> {
    let mut fields = vec![("name", string(theme.tiers[tier].name))];
    if let Some(sprite) = sprites::for_theme(theme.id).and_then(|s| s.get(tier)) {
        fields.push(("sprite", sprite_json(sprite)));
    }
    if let Some(label) = labels::for_theme(theme.id).and_then(|l| l.get(tier)) {
        fields.push(("label", string(label)));
    }
    fields
}

fn sprite_json(sprite: &Sprite) -> String {
    let palette = sprite
        .palette
        .iter()
        .map(|(ch, rgb)| (ch.to_string(), string(&format!("{rgb:06x}"))));
    let rows = sprite.rows.iter().map(|row| string(row));
    object([("palette", object(palette)), ("rows", array(rows))])
}

fn object<K: AsRef<str>>(fields: impl IntoIterator<Item = (K, String)>) -> String {
    let fields: Vec<_> = fields
        .into_iter()
        .map(|(key, value)| format!("{}:{value}", string(key.as_ref())))
        .collect();
    format!("{{{}}}", fields.join(","))
}

fn array(values: impl IntoIterator<Item = String>) -> String {
    let values: Vec<_> = values.into_iter().collect();
    format!("[{}]", values.join(","))
}

/// A JSON string. Only quotes, backslashes and control characters need
/// escaping: the files are UTF-8, so everything else stands for itself.
fn string(text: &str) -> String {
    let mut json = String::from('"');
    for ch in text.chars() {
        match ch {
            '"' | '\\' => json.extend(['\\', ch]),
            '\0'..='\x1f' => json.push_str(&format!("\\u{:04x}", ch as u32)),
            _ => json.push(ch),
        }
    }
    json.push('"');
    json
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn strings_escape_what_json_requires() {
        assert_eq!(string("Atom"), r#""Atom""#);
        assert_eq!(string(r#"a "b" \ c"#), r#""a \"b\" \\ c""#);
        assert_eq!(string("a\nb\tc\u{1f}"), r#""a\u000ab\u0009c\u001f""#);
        assert_eq!(string("Pāṇini’s 🌌 /ʃ/"), "\"Pāṇini’s 🌌 /ʃ/\"");
        assert_eq!(string(""), r#""""#);
    }

    #[test]
    fn values_nest() {
        let list = array(["1".to_string(), string("b")]);
        assert_eq!(object([("a", list)]), r#"{"a":[1,"b"]}"#);
        assert_eq!(array([]), "[]");
        assert_eq!(object::<&str>([]), "{}");
    }

    #[test]
    fn sprites_become_a_palette_and_rows() {
        let mut rows = ["................"; sprites::HEIGHT];
        rows[0] = "\"\\..............";
        let sprite = Sprite {
            name: "Test",
            palette: &[('"', 0x00ff00), ('\\', 0x1c1424)],
            rows,
        };
        let json = sprite_json(&sprite);
        let start = r#"{"palette":{"\"":"00ff00","\\":"1c1424"},"rows":["\"\\..............","#;
        assert!(json.starts_with(start), "{json}");
        assert_eq!(
            json.matches("................").count(),
            sprites::HEIGHT - 1
        );
    }

    #[test]
    fn each_file_has_every_tier_in_order() {
        for theme in &THEMES {
            let mut rest = theme_json(theme);
            for (tier, fact) in theme.tiers.iter().zip(facts::for_theme(theme.id).unwrap()) {
                let start = format!(r#"{{"name":{},"fact":{}"#, string(tier.name), string(fact));
                let at = rest.find(&start).unwrap_or_else(|| panic!("{start}"));
                rest = rest.split_off(at + start.len());
            }
            let pictures = theme_json(theme).matches(r#""sprite":{"#).count()
                + theme_json(theme).matches(r#""label":""#).count();
            let drawn =
                sprites::for_theme(theme.id).is_some() || labels::for_theme(theme.id).is_some();
            assert_eq!(pictures, if drawn { theme.tiers.len() } else { 0 });
        }
    }

    #[test]
    fn top_tiles_has_every_theme() {
        let json = top_tiles_json();
        for theme in &THEMES {
            let top = theme.tiers.last().unwrap().name;
            let entry = format!(r#"{}:{{"name":{}"#, string(theme.id), string(top));
            assert!(json.contains(&entry), "{entry}");
        }
    }

    #[test]
    fn theme_ids_work_as_file_names() {
        for theme in &THEMES {
            let safe = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-';
            assert!(theme.id.chars().all(safe), "{}", theme.id);
            assert_ne!(theme.id, TOP_TILES);
        }
    }

    #[test]
    fn pictures_are_only_for_real_themes() {
        let ids: HashSet<&str> = THEMES.iter().map(|theme| theme.id).collect();
        for id in sprites::ids().chain(labels::ids()) {
            assert!(ids.contains(id), "{id}");
        }
    }

    #[test]
    fn sprites_are_in_tier_order() {
        for theme in &THEMES {
            let Some(sprites) = sprites::for_theme(theme.id) else {
                continue;
            };
            assert_eq!(theme.tiers.len(), sprites.len(), "{}", theme.id);
            for (tier, sprite) in theme.tiers.iter().zip(sprites) {
                assert_eq!(tier.name, sprite.name, "{}", theme.id);
            }
        }
    }

    #[test]
    fn labels_match_their_themes_tiers() {
        for theme in &THEMES {
            let Some(labels) = labels::for_theme(theme.id) else {
                continue;
            };
            assert_eq!(theme.tiers.len(), labels.len(), "{}", theme.id);
        }
    }

    #[test]
    fn no_theme_has_both_sprites_and_labels() {
        for theme in &THEMES {
            let both =
                sprites::for_theme(theme.id).is_some() && labels::for_theme(theme.id).is_some();
            assert!(!both, "{}", theme.id);
        }
    }
}
