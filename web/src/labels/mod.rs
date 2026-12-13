//! Short text labels for the themes the web version draws as stylized text,
//! such as a date or a word in its own script. Only the web version draws
//! these. The terminal can't count on a font with these symbols, so it uses
//! each tier's emoji instead. A theme is drawn with sprites or labels, never
//! both.

/// The longest label, in characters, so it fits on the smallest tile.
#[cfg(test)]
const MAX_CHARS: usize = 6;

/// Theories of language, each by a symbol or the year it was put forward.
const THEORIES: [&str; 12] = [
    "sūtra",  // Panini's rules are sutras
    "Homer",  // Alexandria: Aristarchus edited Homer
    "PIE",    // Comparison: Proto-Indo-European
    "p→f",    // Grimm: Latin pater, English father
    "1878",   // Neogrammar: Osthoff and Brugmann
    "langue", // Saussure
    "/p/",    // Prague: the phoneme
    "1929",   // Sapir
    "1933",   // Bloomfield
    "S→NP",   // Generative: a rewrite rule
    "(r)",    // Labov: the variable (r)
    "☞",      // Optimality: the tableau's winning candidate
];

/// Grammatical features, as short examples: a word, a gloss or a word order.
const SYNTAX: [&str; 11] = [
    "habl-o", // SubjAffix: Spanish, the ending names the subject
    "ka?",    // QParticle: Japanese question particle
    "-miş",   // Evidential: Turkish indirect evidential suffix
    "SOV",    // SOV
    "tayo",   // Clusivity: Tagalog inclusive "we"
    "ERG",    // Ergative: the gloss for ergative case
    "I sing", // NoProDrop: English needs the pronoun
    "m-tu",   // NounClass: Swahili "person", m- being a class prefix
    "VOS",    // VOS
    "OVS",    // OVS
    "OSV",    // OSV
];

/// Every theme drawn with labels, by theme id. Each list is in tier order,
/// lowest first.
const THEMED: [(&str, &[&str]); 2] = [("theories", &THEORIES), ("syntax", &SYNTAX)];

/// A theme's labels, or None if the theme is drawn some other way.
pub fn for_theme(id: &str) -> Option<&'static [&'static str]> {
    THEMED
        .iter()
        .find(|(theme, _)| *theme == id)
        .map(|(_, labels)| *labels)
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
        assert_eq!(for_theme("theories").map(<[_]>::len), Some(12));
        assert_eq!(for_theme("syntax").map(<[_]>::len), Some(11));
        assert!(for_theme("scale").is_none());
        assert!(for_theme("greek").is_none());
        assert!(for_theme("philosophers").is_none());
        assert!(for_theme("arabic").is_none());
        assert!(for_theme("fantasy-works").is_none());
        assert!(for_theme("chinese").is_none());
        assert!(for_theme("scifi-works").is_none());
        assert!(for_theme("logic").is_none());
        assert!(for_theme("indo-european").is_none());
        assert!(for_theme("nope").is_none());
    }
}
