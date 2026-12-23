//! Short text labels for the themes drawn as stylized text, such as a date
//! or a word in its own script. A theme is drawn with sprites or labels, never
//! both.

/// The longest label, in characters, so it fits on the smallest tile.
#[cfg(test)]
const MAX_CHARS: usize = 6;

/// Every theme drawn with labels, by theme id. Each list is in tier order,
/// lowest first. Every theme is drawn with sprites now, so the list is empty,
/// but the label code stays for themes that may use it.
const THEMED: [(&str, &[&str]); 0] = [];

/// A theme's labels, or None if the theme is drawn some other way.
pub fn for_theme(id: &str) -> Option<&'static [&'static str]> {
    THEMED
        .iter()
        .find(|(theme, _)| *theme == id)
        .map(|(_, labels)| *labels)
}

/// The ids of the themes listed above.
#[cfg(test)]
pub fn ids() -> impl Iterator<Item = &'static str> {
    THEMED.iter().map(|(theme, _)| *theme)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn labels_are_short_and_unique() {
        for (theme, labels) in THEMED {
            let unique: HashSet<_> = labels.iter().collect();
            assert_eq!(unique.len(), labels.len(), "{theme}");
            for label in labels {
                let chars = label.chars().count();
                assert!((1..=MAX_CHARS).contains(&chars), "{theme}: {label}");
                assert_eq!(label.trim(), *label, "{theme}: {label}");
            }
        }
    }

    #[test]
    fn themes_are_listed_once() {
        let ids: HashSet<&str> = THEMED.iter().map(|(id, _)| *id).collect();
        assert_eq!(ids.len(), THEMED.len());
        assert!(for_theme("scale").is_none());
        assert!(for_theme("greek").is_none());
        assert!(for_theme("philosophers").is_none());
        assert!(for_theme("arabic").is_none());
        assert!(for_theme("fantasy-works").is_none());
        assert!(for_theme("chinese").is_none());
        assert!(for_theme("scifi-works").is_none());
        assert!(for_theme("logic").is_none());
        assert!(for_theme("indo-european").is_none());
        assert!(for_theme("theories").is_none());
        assert!(for_theme("syntax").is_none());
        assert!(for_theme("nope").is_none());
    }
}
