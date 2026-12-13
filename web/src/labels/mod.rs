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

/// Indo-European languages, each written as the date of its earliest written
/// evidence. PIE was never written, so it shows the asterisk linguists put
/// before a reconstructed form. Irish shares Gothic's century, so it shows its
/// script instead.
const INDO_EUROPEAN: [&str; 12] = [
    "1500s",  // Lithuanian: prayers handwritten about 1515
    "1462",   // Albanian: Pal Engjëlli's baptism formula
    "800s",   // Slavonic: Cyril and Methodius
    "500s",   // Tocharian: Buddhist manuscripts
    "400s",   // Armenian: Mesrop Mashtots's alphabet, 406 or 407
    "Ogham",  // Irish: Primitive Irish in Ogham, from about the 300s
    "300s",   // Gothic: Wulfila's Bible
    "560BC",  // Latin: the Lapis Niger inscription
    "1350BC", // Indo-Aryan: the Mitanni treaty
    "1400BC", // Greek: Linear B
    "1900BC", // Hittite: names in Old Assyrian tablets from Kanesh
    "*PIE",   // PIE: reconstructed, never written
];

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

/// Thinkers, each by a key term in the language they wrote it in.
const PHILOSOPHERS: [&str; 12] = [
    "Geist",  // Hegel: The Phenomenology of Spirit (Geist)
    "Wille",  // Schopenhauer: The World as Will and Representation
    "Harm",   // Mill: the harm principle of On Liberty
    "Angest", // Kierkegaard: The Concept of Anxiety, in Danish
    "Praxis", // Marx
    "Macht",  // Nietzsche: the will to power (Wille zur Macht)
    "Sinn",   // Frege: On Sense and Reference (Über Sinn und Bedeutung)
    "Epoché", // Husserl: bracketing
    "Denote", // Russell: "On Denoting" (1905)
    "Spiel",  // Wittgenstein: the language game (Sprachspiel)
    "Dasein", // Heidegger: Being and Time
    "Néant",  // Sartre: Being and Nothingness (L'Être et le néant)
];

/// Greek philosophers, each by a key term of theirs in Greek.
const GREEK: [&str; 12] = [
    "ὕδωρ",   // Thales: water, the principle of all things
    "ἀρχή",   // Anaximander: the first principle, which he said is boundless
    "ψυχή",   // Pythagoras: the soul, which passes into new bodies
    "λόγος",  // Heraclitus: the account common to all
    "ἔστιν",  // Parmenides: "it is", the way of truth
    "ὀιστός", // Zeno: the arrow, which he argued can't move
    "νεῖκος", // Empedocles: Strife, which parts the four roots
    "ἀρετή",  // Socrates: virtue, or excellence
    "ἄτομον", // Democritus: the uncuttable atom
    "ἰδέα",   // Plato: the Form
    "οὐσία",  // Aristotle: substance
    "ἡδονή",  // Epicurus: pleasure, the goal of life
];

/// French Revolution milestones, each by its month and year, as a calendar
/// would show them. All are unique, since no two fall in the same month.
const REVOLUTION: [&str; 12] = [
    "May 89", // Estates-General: opened 5 May 1789
    "Jun 89", // Tennis Court Oath: 20 June 1789
    "Jul 89", // Bastille: 14 July 1789
    "Aug 89", // Rights of Man: 26 August 1789
    "Oct 89", // Women's March: 5-6 October 1789
    "Jun 91", // Varennes: 20-21 June 1791
    "Sep 92", // Republic: 22 September 1792
    "Jan 93", // Regicide: 21 January 1793
    "Sep 93", // Terror: the order of the day from 5 September 1793
    "Jul 94", // Thermidor: 27 July 1794
    "Nov 95", // Directory: took office in November 1795
    "Nov 99", // Brumaire: 9-10 November 1799
];

/// Ciphers, by the year each one appears, like a date stamped on a file.
const CRYPTOGRAPHY: [&str; 12] = [
    "600BC", // Atbash: Jeremiah, about 600 BC
    "400BC", // Scytale: Lysander's recall, about 403 BC
    "50BC",  // Caesar: his letters, about 50 BC
    "800s",  // al-Kindi: his treatise, 9th century
    "1467",  // Alberti: De componendis cifris
    "1553",  // Vigenère: Bellaso's La cifra
    "1882",  // One-time pad: Frank Miller's codebook
    "1918",  // Enigma: Scherbius's patent
    "1975",  // DES: published in the Federal Register
    "1977",  // RSA: Martin Gardner's column in Scientific American
    "2001",  // AES: FIPS 197
    "2024",  // ML-KEM: FIPS 203
];

/// Empires, by the year each reached its largest area in Taagepera's estimates.
const EMPIRES: [&str; 12] = [
    "2250BC", // Akkadian
    "1380",   // Mali
    "670BC",  // Assyrian
    "1527",   // Inca
    "1690",   // Mughal
    "AD117",  // Roman: Trajan's last year
    "500BC",  // Achaemenid
    "AD720",  // Umayyad
    "1810",   // Spanish
    "1895",   // Russian
    "1270",   // Mongol
    "1920",   // British
];

/// Chinese philosophers, each by a key term of theirs in Chinese characters.
const CHINESE: [&str; 12] = [
    "道",   // Laozi: the Way
    "仁",   // Confucius: humaneness
    "兼愛", // Mozi: inclusive care
    "為我", // Yang Zhu: "for oneself", as Mencius put his teaching
    "義",   // Mencius: righteousness, one of the four sprouts
    "逍遙", // Zhuangzi: free and easy wandering, his first chapter
    "禮",   // Xunzi: ritual, which reshapes a bad nature
    "法",   // Han Feizi: law, the ruler's tool
    "天人", // Dong Zhongshu: Heaven and humans, which respond to each other
    "無",   // Wang Bi: nonbeing, the root of all things
    "理",   // Zhu Xi: principle, or pattern
    "心",   // Wang Yangming: the heart-mind, where principle lies
];

/// Indian philosophers, each by a key term of theirs in Devanagari.
const INDIAN: [&str; 12] = [
    "आत्मन्",  // Yajnavalkya: the self, which he taught is beyond "not this, not this"
    "पुरुष",   // Kapila: spirit, the conscious witness of matter in Samkhya
    "अहिंसा", // Mahavira: non-harming, the Jain cardinal rule
    "भूत",    // Ajita: the elements, all that a person is made of
    "दुःख",   // Buddha: suffering, the first of the four truths
    "परमाणु", // Kanada: the atom
    "प्रमाण", // Gautama: a means of valid knowledge
    "योग",   // Patanjali: yoga, the stilling of the mind
    "शून्य",   // Nagarjuna: empty, as all things are
    "चित्त",  // Vasubandhu: mind, which is all the world is
    "ब्रह्म",  // Shankara: brahman, the one reality
    "भक्ति",  // Ramanuja: devotion, a path to liberation
];

/// Logic, each system or idea as a piece of its notation.
const LOGIC: [&str; 12] = [
    "∴",      // Syllogism: "therefore"
    "p→q",    // Stoic logic: reasoning from conditionals
    "‘man’",  // Supposition: a word standing for itself, as quotes now mark
    "6=2·3",  // Calculemus: Leibniz's number for man, animal (2) times rational (3)
    "x²=x",   // Boolean: Boole's law of classes
    "∀x",     // Quantifier: "for every x"
    "S(n)",   // Peano axioms: the successor of n
    "R∈R?",   // Paradox: is Russell's set a member of itself?
    "1+1=2",  // Principia: famously long in coming
    "□◇",     // Modal: necessarily and possibly
    "⊬G",     // Incomplete: the Gödel sentence can't be proved
    "δ(q,a)", // Computable: a Turing machine's transition function
];

/// Landmark works of fantasy, by the year each was published.
const FANTASY_WORKS: [&str; 12] = [
    "c.1000", // Beowulf: its only manuscript, about 1000
    "1485",   // Morte Darthur: Caxton's printing
    "1592",   // Journey to the West: the Shidetang edition
    "1697",   // Les Contes des Fées: Madame d'Aulnoy
    "1704",   // Nights: Galland's first volume
    "1812",   // Grimm: the first volume
    "1865",   // Alice's Adventures in Wonderland
    "1932",   // Conan: The Phoenix on the Sword, in Weird Tales
    "1937",   // The Hobbit
    "1954",   // The Fellowship of the Ring
    "1968",   // A Wizard of Earthsea
    "1997",   // Harry Potter and the Philosopher's Stone
];

/// Falsafa, each philosopher by a key term in Arabic script. The browser lays
/// out each label right to left on its own.
const ARABIC: [&str; 12] = [
    "عقل",   // al-Kindi: intellect ('aql), his On the Intellect
    "طب",    // al-Razi: medicine (tibb), his Spiritual Medicine
    "مدينة", // al-Farabi: the city (madina) of The Virtuous City
    "واجب",  // Ibn Sina: the Necessary (wajib) Existent
    "تهافت", // al-Ghazali: The Incoherence (tahafut) of the Philosophers
    "حي",    // Ibn Tufayl: Hayy ibn Yaqzan, "Alive, son of Awake"
    "شرح",   // Ibn Rushd: commentary (sharh)
    "دلالة",  // Maimonides: The Guide (dalalat) of the Perplexed
    "إشراق", // Suhrawardi: illumination (ishraq)
    "خيال",  // Ibn Arabi: imagination (khayal)
    "عصبية", // Ibn Khaldun: group feeling (asabiyya)
    "وجود",  // Mulla Sadra: existence (wujud), whose primacy he argued
];

/// Landmark works of science fiction, by the year each was first published,
/// as a serial where there was one.
const SCIFI_WORKS: [&str; 12] = [
    "100s", // True History: Lucian, 2nd century AD
    "1634", // Somnium: published after Kepler's death
    "1666", // The Blazing World
    "1818", // Frankenstein
    "1869", // Twenty Thousand Leagues: serialized from March 1869
    "1895", // The Time Machine: serialized in The New Review
    "1924", // We: in English, in New York
    "1942", // Foundation: its first story in Astounding
    "1961", // Solaris
    "1963", // Dune: serialized in Analog as Dune World
    "1984", // Neuromancer
    "2006", // The Three-Body Problem: serialized in Science Fiction World
];

/// Every theme drawn with labels, by theme id. Each list is in tier order,
/// lowest first.
const THEMED: [(&str, &[&str]); 16] = [
    ("phonemes", &PHONEMES),
    ("databases", &DATABASES),
    ("indo-european", &INDO_EUROPEAN),
    ("theories", &THEORIES),
    ("syntax", &SYNTAX),
    ("philosophers", &PHILOSOPHERS),
    ("greek", &GREEK),
    ("revolution", &REVOLUTION),
    ("cryptography", &CRYPTOGRAPHY),
    ("empires", &EMPIRES),
    ("chinese", &CHINESE),
    ("indian", &INDIAN),
    ("logic", &LOGIC),
    ("fantasy-works", &FANTASY_WORKS),
    ("arabic", &ARABIC),
    ("scifi-works", &SCIFI_WORKS),
];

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
        assert_eq!(for_theme("indo-european").map(<[_]>::len), Some(12));
        assert_eq!(for_theme("theories").map(<[_]>::len), Some(12));
        assert_eq!(for_theme("syntax").map(<[_]>::len), Some(11));
        assert_eq!(for_theme("philosophers").map(<[_]>::len), Some(12));
        assert_eq!(for_theme("greek").map(<[_]>::len), Some(12));
        assert_eq!(for_theme("revolution").map(<[_]>::len), Some(12));
        assert_eq!(for_theme("cryptography").map(<[_]>::len), Some(12));
        assert_eq!(for_theme("logic").map(<[_]>::len), Some(12));
        assert_eq!(for_theme("empires").map(<[_]>::len), Some(12));
        assert_eq!(for_theme("chinese").map(<[_]>::len), Some(12));
        assert_eq!(for_theme("indian").map(<[_]>::len), Some(12));
        assert_eq!(for_theme("fantasy-works").map(<[_]>::len), Some(12));
        assert_eq!(for_theme("arabic").map(<[_]>::len), Some(12));
        assert_eq!(for_theme("scifi-works").map(<[_]>::len), Some(12));
        assert!(for_theme("scale").is_none());
        assert!(for_theme("nope").is_none());
    }
}
