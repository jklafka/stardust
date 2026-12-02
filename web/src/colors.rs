//! Checks the page's color schemes in `web/www/style.css`. Nothing else tests
//! the page, so this reads the stylesheet as text and holds every scheme to
//! WCAG AA contrast for the color pairs the page draws text with.

use std::collections::HashMap;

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

/// The `--token: #rrggbb;` declarations in the first block after `selector`.
fn tokens_after(selector: &str) -> HashMap<String, u32> {
    let start = STYLE
        .find(selector)
        .unwrap_or_else(|| panic!("no {selector} in style.css"));
    let open = start + STYLE[start..].find('{').unwrap();
    let close = open + STYLE[open..].find('}').unwrap();
    STYLE[open + 1..close]
        .split(';')
        .filter_map(|line| {
            let (name, value) = line.trim().split_once(':')?;
            let hex = value.trim().strip_prefix('#')?;
            let rgb = u32::from_str_radix(hex, 16)
                .ok()
                .filter(|_| hex.len() == 6)?;
            Some((name.strip_prefix("--")?.to_string(), rgb))
        })
        .collect()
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
