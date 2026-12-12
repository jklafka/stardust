//! Short text labels for the themes the web version draws as stylized text,
//! such as a phoneme's IPA symbol. Only the web version draws these. The
//! terminal can't count on a font with these symbols, so it uses each tier's
//! emoji instead. A theme is drawn with sprites or labels, never both.

/// The longest label, in characters, so it fits on the smallest tile.
#[cfg(test)]
const MAX_CHARS: usize = 6;

/// Consonants by place of articulation, written as phonemes between slashes.
const PHONEMES: [&str; 12] = [
    "/p/", // Bilabial
    "/f/", // Lip-teeth (labiodental)
    "/θ/", // Dental
    "/t/", // Alveolar
    "/ʃ/", // Post-ridge (postalveolar)
    "/ʈ/", // Retroflex
    "/j/", // Palatal
    "/k/", // Velar
    "/q/", // Uvular
    "/ħ/", // Pharyngeal
    "/ʜ/", // Epiglottal
    "/ʔ/", // Glottal
];

/// Databases, as code names, file types and formats from each one's world.
const DATABASES: [&str; 12] = [
    "1890",   // Punch card: the census it tallied
    "IDS",    // IDS
    "Apollo", // IMS: built to track Apollo parts
    "SEQUEL", // System R: SQL's first name
    "V2",     // Oracle: its first release was Version 2
    ".DBF",   // dBase: its table files
    "PG",     // Postgres
    "LAMP",   // MySQL: the M in the LAMP stack
    ".db",    // SQLite: a database in one file
    "1 PB",   // Bigtable: built for petabytes
    "BSON",   // MongoDB: how it stores documents
    "GPS",    // Spanner: GPS clocks keep its time
];

/// Every theme drawn with labels, by theme id. Each list is in tier order,
/// lowest first.
const THEMED: [(&str, &[&str]); 2] = [("phonemes", &PHONEMES), ("databases", &DATABASES)];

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
        assert_eq!(for_theme("phonemes").map(<[_]>::len), Some(12));
        assert_eq!(for_theme("databases").map(<[_]>::len), Some(12));
        assert!(for_theme("scale").is_none());
        assert!(for_theme("nope").is_none());
    }
}
