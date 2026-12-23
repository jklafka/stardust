//! Checks the page's color schemes and every theme's tile colors in
//! `web/www/style.css`. Nothing else tests the page, so this reads the
//! stylesheet as text. It holds every scheme to WCAG AA contrast for the color
//! pairs the page draws text with, and checks that tiles have readable ink and
//! Tetris pieces look different from each other.

use std::collections::{HashMap, HashSet};

use stardust_core::tetris::{self, Piece};
use stardust_core::{THEMES, Theme};

const STYLE: &str = include_str!("../www/style.css");

/// Every scheme, by its `data-colors` id. `web/www/app.js` lists the same ids.
const SCHEMES: [&str; 5] = ["night", "dracula", "gruvbox", "mocha", "latte"];

/// Every token a scheme must set.
const TOKENS: [&str; 7] = [
    "space",
    "panel",
    "empty",
    "text",
    "muted",
    "accent",
    "on-accent",
];

/// Foreground and background pairs the page uses for text.
const PAIRS: [(&str, &str); 8] = [
    ("text", "space"),
    ("text", "panel"),
    ("text", "empty"),
    ("muted", "space"),
    ("muted", "panel"),
    ("accent", "space"),
    ("accent", "panel"),
    ("on-accent", "accent"),
];

/// WCAG AA for normal-size text.
const MIN_CONTRAST: f64 = 4.5;

/// For the ink on tiles, WCAG AA's level for large text and graphics. Several
/// themes' tiles are between this and `MIN_CONTRAST`.
const MIN_INK_CONTRAST: f64 = 3.0;

/// How far apart two Tetris pieces' colors must be, as a distance in RGB: at
/// least a full step of the 6x6x6 color cube most tile colors come from.
const MIN_PIECE_DISTANCE: f64 = 40.0;

/// The `--token: #rrggbb;` or `#rgb` declarations in the first block after
/// `selector`, ignoring comments.
fn tokens_after(selector: &str) -> HashMap<String, u32> {
    let style = without_comments(STYLE);
    let start = style
        .find(selector)
        .unwrap_or_else(|| panic!("no {selector} in style.css"));
    let open = start + style[start..].find('{').unwrap();
    let close = open + style[open..].find('}').unwrap();
    style[open + 1..close]
        .split(';')
        .filter_map(|line| {
            let (name, value) = line.trim().split_once(':')?;
            let hex = value.trim().strip_prefix('#')?;
            let digits = u32::from_str_radix(hex, 16).ok()?;
            let rgb = match hex.len() {
                6 => digits,
                3 => {
                    (digits >> 8 & 0xf) * 0x110000
                        + (digits >> 4 & 0xf) * 0x1100
                        + (digits & 0xf) * 0x11
                }
                _ => return None,
            };
            Some((name.strip_prefix("--")?.to_string(), rgb))
        })
        .collect()
}

fn without_comments(css: &str) -> String {
    let mut parts = css.split("/*");
    let mut kept = parts.next().unwrap().to_string();
    for part in parts {
        kept.push_str(part.split_once("*/").unwrap().1);
    }
    kept
}

fn luminance(rgb: u32) -> f64 {
    let channel = |shift: u32| {
        let c = ((rgb >> shift) & 0xff) as f64 / 255.0;
        if c <= 0.03928 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * channel(16) + 0.7152 * channel(8) + 0.0722 * channel(0)
}

fn contrast(a: u32, b: u32) -> f64 {
    let (la, lb) = (luminance(a), luminance(b));
    (la.max(lb) + 0.05) / (la.min(lb) + 0.05)
}

/// Each tier's tile color and the ink drawn on it, in tier order. The default
/// theme's are the stylesheet's first tokens, and each other theme sets its own.
fn tile_colors(theme: &Theme) -> Vec<(u32, u32)> {
    let tokens = if theme.id == THEMES[0].id {
        tokens_after(":root")
    } else {
        tokens_after(&format!(":root[data-theme=\"{}\"]", theme.id))
    };
    let token = |name: String| {
        *tokens
            .get(&name)
            .unwrap_or_else(|| panic!("{} has no --{name}", theme.id))
    };
    (1..=theme.tiers.len())
        .map(|n| (token(format!("tile-{n}")), token(format!("ink-{n}"))))
        .collect()
}

fn distance(a: u32, b: u32) -> f64 {
    let channel = |rgb: u32, shift: u32| ((rgb >> shift) & 0xff) as f64;
    [16, 8, 0]
        .map(|shift| (channel(a, shift) - channel(b, shift)).powi(2))
        .iter()
        .sum::<f64>()
        .sqrt()
}

#[test]
fn every_theme_colors_each_tile_differently_with_readable_ink() {
    for theme in &THEMES {
        let colors = tile_colors(theme);
        let tiles: HashSet<_> = colors.iter().map(|&(tile, _)| tile).collect();
        assert_eq!(tiles.len(), theme.tiers.len(), "{}", theme.id);
        for (index, &(tile, ink)) in colors.iter().enumerate() {
            let (n, ratio) = (index + 1, contrast(tile, ink));
            assert!(
                ratio >= MIN_INK_CONTRAST,
                "{}: --ink-{n} on --tile-{n} is {ratio:.2}:1, below {MIN_INK_CONTRAST}:1",
                theme.id
            );
        }
    }
}

#[test]
fn tetris_pieces_have_clearly_different_colors_in_every_theme() {
    // Themes that don't fit are never played in Tetris.
    for theme in THEMES.iter().filter(|theme| tetris::theme_fits(theme)) {
        let colors = tile_colors(theme);
        for (i, a) in Piece::ALL.iter().enumerate() {
            for b in &Piece::ALL[i + 1..] {
                let apart = distance(colors[a.tier()].0, colors[b.tier()].0);
                assert!(
                    apart >= MIN_PIECE_DISTANCE,
                    "{}: {a:?} and {b:?} look alike",
                    theme.id
                );
            }
        }
    }
}

#[test]
fn every_scheme_sets_every_token_with_readable_contrast() {
    for scheme in SCHEMES {
        let tokens = tokens_after(&format!("[data-colors=\"{scheme}\"]"));
        for token in TOKENS {
            assert!(tokens.contains_key(token), "{scheme} has no --{token}");
        }
        for (fg, bg) in PAIRS {
            let ratio = contrast(tokens[fg], tokens[bg]);
            assert!(
                ratio >= MIN_CONTRAST,
                "{scheme}: --{fg} on --{bg} is {ratio:.2}:1, below {MIN_CONTRAST}:1"
            );
        }
    }
}

#[test]
fn auto_uses_latte_when_the_device_is_light() {
    assert_eq!(
        tokens_after(":root:not([data-colors])"),
        tokens_after("[data-colors=\"latte\"]")
    );
}

#[test]
fn contrast_matches_known_values() {
    assert!((contrast(0x000000, 0xffffff) - 21.0).abs() < 1e-9);
    assert!((contrast(0x777777, 0xffffff) - 4.48).abs() < 0.01);
}
