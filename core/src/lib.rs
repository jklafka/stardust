//! The rules of the game, independent of the page that shows it.

pub mod facts;
pub mod tree;

use tree::Unlocks;

pub struct Tier {
    /// Short enough for the smallest tiles: at most `MAX_NAME_LEN` bytes.
    pub name: &'static str,
    /// The whole name, shown wherever it fits. The same as `name` unless the
    /// name is abbreviated, such as "Schopen." for "Schopenhauer". At most
    /// `MAX_FULL_NAME_CHARS`.
    pub full_name: &'static str,
    pub glyph: char,
}

const fn tier(name: &'static str, glyph: char) -> Tier {
    abbreviated_tier(name, name, glyph)
}

/// A tier whose name is too long for small tiles, so they show `name` and
/// roomier places show `full_name`.
const fn abbreviated_tier(name: &'static str, full_name: &'static str, glyph: char) -> Tier {
    Tier {
        name,
        full_name,
        glyph,
    }
}

/// The longest tier name, in bytes, so it fits the smallest tiles.
pub const MAX_NAME_LEN: usize = 10;

/// The longest full tier name, in characters, so it fits the tier list.
pub const MAX_FULL_NAME_CHARS: usize = 13;

/// No theme has more tiers than this, and no board's top rank is higher.
pub const MAX_RANK: u8 = 12;

/// A set of names and glyphs for the tiles, whose colors are in
/// `web/www/style.css` and whose facts are in `facts`. Themes change only how the game looks: rules, scoring
/// and tile ranks are the same in every theme.
pub struct Theme {
    /// Stable identifier, used when saving the choice.
    pub id: &'static str,
    pub name: &'static str,
    pub win_message: &'static str,
    /// For a theme with 12 tiers, the index of the tier that only 12-tier
    /// boards use. 11-tier boards skip it, so they keep the tiers they had
    /// before themes had 12. It's never the top tier, so the win message suits
    /// every board. None for a theme with 11 tiers, which fits only 11-tier
    /// boards. See `Theme::fits`.
    pub extra_tier: Option<usize>,
    /// 11 or 12 tiers, lowest first. Two tiles of one tier merge into the next
    /// tier the board uses. See `Theme::tier_index`.
    pub tiers: &'static [Tier],
}

impl Theme {
    /// Whether the theme has tiers for a board with this top rank: exactly as
    /// many, or one more that it can skip.
    pub fn supports_top_rank(&self, top_rank: u8) -> bool {
        let count = self.tiers.len();
        top_rank as usize == count || (self.extra_tier.is_some() && top_rank as usize + 1 == count)
    }

    /// Whether the theme can be played on this mode's board.
    pub fn fits(&self, mode: &Mode) -> bool {
        self.supports_top_rank(mode.top_rank)
    }

    /// The index into `tiers`, and the theme's facts, of a rank from 1 to `top_rank`, on a
    /// board the theme supports (see `Theme::supports_top_rank`).
    pub fn tier_index(&self, rank: u8, top_rank: u8) -> usize {
        let index = rank as usize - 1;
        match self.extra_tier {
            Some(extra) if (top_rank as usize) < self.tiers.len() && index >= extra => index + 1,
            _ => index,
        }
    }

    /// The tier for a rank from 1 to `top_rank`.
    pub fn tier(&self, rank: u8, top_rank: u8) -> &Tier {
        &self.tiers[self.tier_index(rank, top_rank)]
    }
}

/// The longest fact, in characters. Each fact is a full paragraph in a literary
/// tone, and this keeps it to a comfortable read under the tier list.
pub const MAX_FACT_CHARS: usize = 700;

/// Every theme. The first is the default.
pub const THEMES: [Theme; 28] = [
    // The page draws these tiers as sprites. See web/src/sprites/.
    Theme {
        id: "scale",
        name: "Scale",
        win_message: "You made a Universe!",
        extra_tier: Some(1),
        tiers: &[
            tier("Atom", '🔬'),
            tier("Virus", '🧬'),
            tier("Cell", '🦠'),
            tier("Flea", '🦗'),
            tier("Mouse", '🐁'),
            tier("Human", '🧍'),
            tier("Whale", '🐋'),
            tier("Mountain", '🗻'),
            tier("Planet", '🌍'),
            tier("Star", '⭐'),
            tier("Galaxy", '🌀'),
            tier("Universe", '🌌'),
        ],
    },
    // The page draws these tiers as sprites. See web/src/sprites/.
    Theme {
        id: "fantasy",
        name: "Fantasy",
        win_message: "You trained a Wizard!",
        extra_tier: Some(9),
        tiers: &[
            tier("Bard", '🎻'),
            tier("Rogue", '🥷'),
            tier("Fighter", '🤺'),
            tier("Ranger", '🏹'),
            tier("Monk", '🥋'),
            tier("Barbarian", '🪓'),
            tier("Druid", '🌿'),
            tier("Cleric", '📿'),
            tier("Warlock", '💀'),
            tier("Sorcerer", '🔮'),
            tier("Paladin", '🏰'),
            tier("Wizard", '🧙'),
        ],
    },
    // The page draws these tiers as sprites too. The middle tiers are
    // the Mohs hardness scale, between the softest and hardest forms of carbon.
    Theme {
        id: "minerals",
        name: "Minerals",
        win_message: "You made a Diamond!",
        extra_tier: Some(10),
        tiers: &[
            tier("Graphite", '🪨'),
            tier("Talc", '🧼'),
            tier("Gypsum", '🪟'),
            tier("Calcite", '🟧'),
            tier("Fluorite", '🟪'),
            tier("Apatite", '🦷'),
            tier("Feldspar", '🧱'),
            tier("Quartz", '🔮'),
            tier("Topaz", '🟡'),
            tier("Corundum", '🔴'),
            tier("Moissanite", '🌠'),
            tier("Diamond", '💎'),
        ],
    },
    // The page draws these tiers as sprites too. See web/src/sprites/.
    Theme {
        id: "fusion",
        name: "Fusion",
        win_message: "You forged Uranium!",
        extra_tier: Some(8),
        tiers: &[
            tier("Quark", '✨'),
            tier("Proton", '🔴'),
            tier("Hydrogen", '💧'),
            tier("Helium", '🎈'),
            tier("Carbon", '💎'),
            tier("Oxygen", '💨'),
            tier("Neon", '🏮'),
            tier("Silicon", '💻'),
            tier("Nickel", '🧲'),
            tier("Iron", '🔩'),
            tier("Gold", '🪙'),
            tier("Uranium", '🟢'),
        ],
    },
    // The page draws these tiers as sprites too. See web/src/sprites/.
    Theme {
        id: "computing",
        name: "Computing",
        win_message: "You built the Internet!",
        extra_tier: Some(2),
        tiers: &[
            tier("Transistor", '🔌'),
            tier("Logic gate", '🚪'),
            tier("Flip-flop", '🩴'),
            tier("Adder", '🧮'),
            tier("ALU", '🔣'),
            tier("CPU", '🧠'),
            tier("Opcode", '🔢'),
            tier("Assembly", '📝'),
            tier("Compiler", '🏭'),
            tier("OS", '💻'),
            tier("App", '📱'),
            tier("Internet", '🌐'),
        ],
    },
    // The history of communication, in the order each way first appeared. The
    // page draws these tiers as sprites too. See web/src/sprites/.
    Theme {
        id: "messages",
        name: "Messages",
        win_message: "You built a Smartphone!",
        extra_tier: Some(10),
        tiers: &[
            tier("Cave art", '🦬'),
            tier("Cuneiform", '🧱'),
            tier("Alphabet", '🔤'),
            tier("Paper", '📜'),
            tier("Printing", '📰'),
            tier("Telegraph", '📨'),
            tier("Telephone", '📞'),
            tier("Radio", '📻'),
            tier("Television", '📺'),
            tier("Satellite", '📡'),
            tier("Email", '📧'),
            tier("Smartphone", '📱'),
        ],
    },
    // The page draws these tiers as sprites too. See web/src/sprites/.
    // Tiers follow the order the groups first appear in the fossil record. Mosses
    // come late because their oldest certain fossils are only about 330 million
    // years old, though their lineage is much older.
    Theme {
        id: "botany",
        name: "Botany",
        win_message: "You grew a Flower!",
        extra_tier: Some(6),
        tiers: &[
            tier("Algae", '🌊'),
            tier("Liverwort", '🍀'),
            tier("Clubmoss", '🪴'),
            tier("Fern", '🌿'),
            tier("Horsetail", '🎋'),
            tier("Seed fern", '🌰'),
            tier("Scale tree", '🪵'),
            tier("Moss", '🌱'),
            tier("Conifer", '🌲'),
            tier("Cycad", '🌴'),
            tier("Ginkgo", '🍂'),
            tier("Flower", '🌸'),
        ],
    },
    // Prehistoric animals in the order their genus, species or group first
    // appears in the fossil record (dates from Wikipedia's articles and their
    // sources): trilobites about 521 million years ago (Ma), Anomalocaris about
    // 520 Ma, eurypterids (sea scorpions) about 480 Ma, placoderms about 439 Ma,
    // Tiktaalik about 375 Ma, Dimetrodon about 294 Ma, ichthyosaurs about 250
    // Ma, stegosaurs in the Middle Jurassic, over 165 Ma, Archaeopteryx about
    // 151 Ma, Tyrannosaurus about 69 Ma, Smilodon about 2.5 Ma, and the woolly
    // mammoth about 400,000 years ago. The mammoth genus is older, about 5 Ma,
    // so the top tier is the woolly mammoth. The sea scorpion is the extra tier.
    // The page draws these tiers as sprites too. See web/src/sprites/.
    Theme {
        id: "fossils",
        name: "Fossils",
        win_message: "You raised a Mammoth!",
        extra_tier: Some(2),
        tiers: &[
            tier("Trilobite", '🪲'),
            abbreviated_tier("Anomalo.", "Anomalocaris", '🦑'),
            abbreviated_tier("Sea scorp.", "Sea scorpion", '🦂'),
            tier("Placoderm", '🦈'),
            tier("Tiktaalik", '🐟'),
            tier("Dimetrodon", '🦎'),
            abbreviated_tier("Ichthyo.", "Ichthyosaur", '🐬'),
            tier("Stegosaur", '🦕'),
            abbreviated_tier("Archaeop.", "Archaeopteryx", '🪶'),
            abbreviated_tier("Tyranno.", "Tyrannosaurus", '🦖'),
            tier("Smilodon", '🐅'),
            tier("Mammoth", '🦣'),
        ],
    },
    // Our lineage and its relatives, in the order they first appear in the
    // fossil record, by the age of the oldest fossils widely assigned to each
    // (Smithsonian Human Origins dates where it gives them): Sahelanthropus
    // (Toumaï, 7-6 million years ago), Orrorin (6), Ardipithecus (5.8),
    // Australopithecus (4.2), Kenyanthropus (3.5), Paranthropus (2.7), Homo
    // habilis (2.4), Homo erectus (1.9), Homo antecessor (over 0.8),
    // Neanderthals (0.43, Sima de los Huesos), Homo naledi (0.335) and Homo
    // sapiens (about 0.3, Jebel Irhoud). Sahelanthropus goes by its skull's
    // nickname, because its genus name is too long for the panel. The order
    // leaves out Denisovans and Homo floresiensis: their own fossils are younger
    // than the oldest Homo sapiens, so they'd have to come after the top tier.
    // Kenyanthropus, whose only skull is too distorted to settle whether it's
    // its own genus, is the extra tier. The page draws these tiers as sprites.
    // See web/src/sprites/.
    Theme {
        id: "hominins",
        name: "Hominins",
        win_message: "You became human!",
        extra_tier: Some(4),
        tiers: &[
            tier("Toumaï", '💀'),
            tier("Orrorin", '🦴'),
            abbreviated_tier("Ardipith.", "Ardipithecus", '🌳'),
            abbreviated_tier("Australop.", "Australopith", '👣'),
            abbreviated_tier("Kenyanth.", "Kenyanthropus", '🪨'),
            abbreviated_tier("Paranth.", "Paranthropus", '🥜'),
            tier("H. habilis", '🔨'),
            tier("H. erectus", '🔥'),
            abbreviated_tier("H. antec.", "H. antecessor", '🧭'),
            abbreviated_tier("Neandert.", "Neanderthal", '🦣'),
            tier("H. naledi", '⭐'),
            tier("H. sapiens", '🧍'),
        ],
    },
    // Animals in the order people first domesticated them, by the earliest
    // well-supported evidence, archaeological or genetic:
    // - Dog: a sick puppy cared for and buried with people at Bonn-Oberkassel,
    //   about 14,200 years ago (Janssens et al. 2018). Genetics suggests the
    //   bond is older, perhaps much older.
    // - Sheep, about 11,000 to 10,500 years ago; taurine cattle, about 11,000
    //   to 10,000; pigs, about 10,500 to 10,000 (Zeder 2008, PNAS). These
    //   three overlap, so they're ordered by the start of each range. Goats,
    //   as old as sheep and much like them, are left out.
    // - Cat: buried with a person at Shillourokambos, Cyprus, about 9,500
    //   years ago (Vigne et al. 2004), though it may have been tamed rather
    //   than domestic.
    // - Donkey, about 7,000 years ago in East Africa (Todd et al. 2022), and
    //   llama and alpaca, about 6,000 to 7,000 in the Andes (Kadwell et al.
    //   2001). These two overlap too.
    // - Silkworm: silk cloth in China is over 5,000 years old, the weakest
    //   date here, and well before the horse either way.
    // - Horse: the lineage of today's horses, from the lower Volga-Don, about
    //   4,200 years ago (Librado et al. 2021).
    // - Chicken: the oldest sure bones, at Ban Non Wat, Thailand, 1650 to 1250
    //   BCE (Peters et al. 2022).
    // - Dromedary: southeast Arabia, late second millennium BCE (Almathen et
    //   al. 2016).
    // - Goldfish: bred from crucian carp in China, kept at the Song court
    //   about 1,000 years ago (Chen et al. 2020).
    // The donkey is the extra tier, so only 12-tier boards show it: the horse
    // already stands for the equids. The page draws these tiers as sprites
    // too. See web/src/sprites/.
    Theme {
        id: "domestication",
        name: "Tamed",
        win_message: "You bred a Goldfish!",
        extra_tier: Some(5),
        tiers: &[
            tier("Dog", '🐕'),
            tier("Sheep", '🐑'),
            tier("Cattle", '🐄'),
            tier("Pig", '🐖'),
            tier("Cat", '🐈'),
            tier("Donkey", '🫏'),
            tier("Llama", '🦙'),
            tier("Silkworm", '🐛'),
            tier("Horse", '🐎'),
            tier("Chicken", '🐓'),
            tier("Dromedary", '🐪'),
            tier("Goldfish", '🐠'),
        ],
    },
    // Chinese dynasties in order, skipping the periods of division between
    // them. Xia, which archaeology hasn't confirmed, is the extra tier, so only
    // 12-tier boards show it. The page draws these tiers as sprites too.
    // See web/src/sprites/.
    Theme {
        id: "dynasties",
        name: "Dynasties",
        win_message: "You reached the Qing!",
        extra_tier: Some(0),
        tiers: &[
            tier("Xia", '🌊'),
            tier("Shang", '🐢'),
            tier("Zhou", '🔔'),
            tier("Qin", '🧱'),
            tier("Han", '🐫'),
            tier("Jin", '📜'),
            tier("Sui", '🛶'),
            tier("Tang", '🐎'),
            tier("Song", '🧭'),
            tier("Yuan", '🏹'),
            tier("Ming", '🏺'),
            tier("Qing", '🐉'),
        ],
    },
    // Consonants by place of articulation, from the lips to the throat. Names
    // stay short enough for a small tile, so labiodental is "Lip-teeth" and
    // postalveolar is "Post-ridge", the ridge being the alveolar ridge. The
    // page draws these tiers as sprites. See web/src/sprites/.
    // Epiglottal is the extra tier, so only 12-tier boards show it: it's the
    // rarest place here, and some phoneticians (Esling) count it as part of
    // the pharyngeal place, telling the two apart by manner instead.
    Theme {
        id: "phonemes",
        name: "Phonemes",
        win_message: "You reached the glottis!",
        extra_tier: Some(10),
        tiers: &[
            tier("Bilabial", '👄'),
            tier("Lip-teeth", '🫦'),
            tier("Dental", '🦷'),
            tier("Alveolar", '👅'),
            tier("Post-ridge", '🤫'),
            tier("Retroflex", '🌀'),
            tier("Palatal", '🦴'),
            tier("Velar", '👃'),
            tier("Uvular", '🍇'),
            tier("Pharyngeal", '🧣'),
            tier("Epiglottal", '🚪'),
            tier("Glottal", '🎤'),
        ],
    },
    // Databases in the order they appeared, from the punched cards of the
    // 1890 US census through the first database systems (GE's IDS in use by
    // 1964, then IBM's IMS in 1968) and SQL's start in System R, to Google's
    // Spanner. The page draws each tier as a pixel-art sprite of its
    // era's hardware or a plain symbol of it, never a product's logo. See
    // web/src/sprites/. dBase (dBASE II, 1980) is the extra tier, so only
    // 12-tier boards show it: it's the one desktop product on a ladder of
    // systems that shaped big databases, and nothing later builds on it.
    Theme {
        id: "databases",
        name: "Databases",
        win_message: "You built Spanner!",
        extra_tier: Some(5),
        tiers: &[
            tier("Punch card", '🎫'),
            tier("IDS", '🔗'),
            tier("IMS", '🚀'),
            tier("System R", '🔬'),
            tier("Oracle", '🔮'),
            tier("dBase", '💾'),
            tier("Postgres", '🐘'),
            tier("MySQL", '🐬'),
            tier("SQLite", '📱'),
            tier("Bigtable", '🌍'),
            tier("MongoDB", '🍃'),
            tier("Spanner", '🌐'),
        ],
    },
    // Indo-European languages, one per branch, from the most recently written
    // down to the earliest attested, with reconstructed Proto-Indo-European on
    // top. Each is dated by its earliest written evidence, its own or inside
    // another language's text: Indo-Aryan by the gods' names in a Mitanni
    // treaty, since the Rigveda was handed down orally, Greek by Linear B, and
    // Hittite by names in Old Assyrian tablets from Kanesh. Irish counts from
    // Primitive Irish in Ogham. The page draws these tiers as sprites
    // of the objects that hold that evidence. See web/src/sprites/.
    // Lithuanian, whose first text is the youngest, is the extra tier, so only
    // 12-tier boards show it.
    Theme {
        id: "indo-european",
        name: "Indo-Euro",
        win_message: "You reconstructed PIE!",
        extra_tier: Some(0),
        tiers: &[
            tier("Lithuanian", '📖'),
            tier("Albanian", '🦅'),
            tier("Slavonic", '🔤'),
            tier("Tocharian", '🐫'),
            tier("Armenian", '🍇'),
            tier("Irish", '🪨'),
            tier("Gothic", '🪶'),
            tier("Latin", '🐺'),
            tier("Indo-Aryan", '🐎'),
            tier("Greek", '🏺'),
            tier("Hittite", '🧱'),
            tier("PIE", '🐑'),
        ],
    },
    // Theories of language in the order they were put forward, each dated by
    // its founding work or event, so the order is strictly chronological. The
    // relativity tier is Sapir's, dated by his 1929 essay: Whorf's essays came
    // after Bloomfield's Language (1933). The page draws each tier as a
    // pixel-art sprite of one object that stands for it. See web/src/sprites/.
    // Alexandrian philology is the extra tier, so only 12-tier boards show it:
    // it's textual criticism of Homer more than a theory of language, and
    // Panini already stands for ancient grammar.
    Theme {
        id: "theories",
        name: "Theories",
        win_message: "You reached Optimality!",
        extra_tier: Some(1),
        tiers: &[
            tier("Panini", '🪷'),
            tier("Alexandria", '📜'),
            tier("Comparison", '🌳'),
            tier("Grimm", '🐺'),
            tier("Neogrammar", '📏'),
            tier("Saussure", '📄'),
            tier("Prague", '🏰'),
            tier("Sapir", '👓'),
            tier("Bloomfield", '🔬'),
            tier("Generative", '🧠'),
            tier("Labov", '🏬'),
            tier("Optimality", '👉'),
        ],
    },
    // Grammatical features of the world's languages, from the most common to
    // the rarest, by the share of languages with each in the World Atlas of
    // Language Structures (WALS, wals.info). Each tier is one WALS value, or a
    // sum of values, such as every position of a question particle. Chapters
    // sample different languages, so tiers compare shares, not counts. The
    // climb ends on the three rarest word orders, and OSV, the dominant order
    // in only 4 of 1,376 languages, is the top. With 11 tiers, it fits only
    // the 4x4 board. The page draws these tiers as sprites, small
    // diagrams of word blocks. See web/src/sprites/syntax.rs.
    Theme {
        id: "syntax",
        name: "Syntax",
        win_message: "You found OSV!",
        extra_tier: None,
        tiers: &[
            tier("SubjAffix", '🧩'),
            tier("QParticle", '💬'),
            tier("Evidential", '👀'),
            tier("SOV", '🗾'),
            tier("Clusivity", '🫂'),
            tier("Ergative", '🧊'),
            tier("NoProDrop", '👤'),
            tier("NounClass", '🦁'),
            tier("VOS", '🌴'),
            tier("OVS", '🐆'),
            tier("OSV", '💎'),
        ],
    },
    // Philosophers of the 19th and 20th centuries, from Hegel to Sartre, the
    // line-up of a standard survey course, in order of birth. Wittgenstein
    // and Heidegger were both born in 1889, Wittgenstein first, in April.
    // Three names are too long for small tiles, so those shorten them where
    // the word divides, and everywhere else shows them whole.
    // The page draws these tiers as pixel-art portraits. See
    // web/src/sprites/philosophers.rs.
    // Mill is the extra tier, so only 12-tier boards show him: the course
    // follows two lines, idealism to existentialism and Frege to
    // Wittgenstein, and he belongs to neither.
    Theme {
        id: "philosophers",
        name: "Thinkers",
        win_message: "You reached Sartre!",
        extra_tier: Some(2),
        tiers: &[
            tier("Hegel", '🦉'),
            abbreviated_tier("Schopen.", "Schopenhauer", '🐩'),
            tier("Mill", '🗽'),
            abbreviated_tier("Kierke.", "Kierkegaard", '🎭'),
            tier("Marx", '🏭'),
            tier("Nietzsche", '🔨'),
            tier("Frege", '⭐'),
            tier("Husserl", '🔍'),
            tier("Russell", '💈'),
            abbreviated_tier("Wittgen.", "Wittgenstein", '🪜'),
            tier("Heidegger", '🌲'),
            tier("Sartre", '🚪'),
        ],
    },
    // Greek philosophers, from Thales to Epicurus, the line-up of a standard
    // ancient philosophy survey, in order of birth. Dates before Socrates are
    // ancient estimates. Zeno and Empedocles were born about the same time,
    // and Zeno comes first because Apollodorus put his prime twenty years
    // earlier. Democritus, though counted among the pre-Socratics, was born
    // after Socrates. The page draws these tiers as pixel-art
    // portraits. See web/src/sprites/greek.rs.
    // Empedocles is the extra tier, so only 12-tier boards show him: the
    // course carries Democritus's answer to Parmenides on to Epicurus.
    Theme {
        id: "greek",
        name: "Greeks",
        win_message: "You reached Epicurus!",
        extra_tier: Some(6),
        tiers: &[
            tier("Thales", '💧'),
            abbreviated_tier("Anaximan.", "Anaximander", '🐟'),
            tier("Pythagoras", '📐'),
            tier("Heraclitus", '🔥'),
            tier("Parmenides", '🌙'),
            tier("Zeno", '🐢'),
            tier("Empedocles", '🌋'),
            tier("Socrates", '🪰'),
            tier("Democritus", '😄'),
            tier("Plato", '🏫'),
            tier("Aristotle", '🐙'),
            tier("Epicurus", '🏡'),
        ],
    },
    // Milestones of the French Revolution in order, from the Estates-General of
    // May 1789 to Bonaparte's coup of 18 Brumaire, November 1799, where most
    // histories end it. The page draws each tier as a pixel-art sprite
    // of an emblem of its event. See web/src/sprites/. The Women's March on
    // Versailles is the extra tier, so only 12-tier boards show it: of the
    // twelve, it's the one a short course most often folds into another.
    Theme {
        id: "revolution",
        name: "1789",
        win_message: "You reached 18 Brumaire!",
        extra_tier: Some(4),
        tiers: &[
            tier("Estates", '🪶'),
            abbreviated_tier("Tennis.", "Tennis Oath", '🎾'),
            tier("Bastille", '🏰'),
            abbreviated_tier("Rights.", "Rights of Man", '📜'),
            abbreviated_tier("Women's M.", "Women's March", '🥖'),
            tier("Varennes", '🐎'),
            tier("Republic", '🐓'),
            tier("Regicide", '👑'),
            tier("Terror", '🔪'),
            tier("Thermidor", '🦞'),
            tier("Directory", '🎩'),
            tier("Brumaire", '🌁'),
        ],
    },
    // Ciphers in the order they appear in the record, from the letter swaps
    // of the Hebrew Bible to the post-quantum standard NIST approved in 2024.
    // The page draws each tier as a pixel-art sprite of its device or
    // a symbol of it. See web/src/sprites/.
    // The scytale is the extra tier, so only 12-tier boards show it: it's the
    // least certain, since some historians doubt it ever hid a message.
    Theme {
        id: "cryptography",
        name: "Ciphers",
        win_message: "You went post-quantum!",
        extra_tier: Some(1),
        tiers: &[
            tier("Atbash", '📜'),
            tier("Scytale", '🪵'),
            tier("Caesar", '🦅'),
            tier("al-Kindi", '📊'),
            tier("Alberti", '🧭'),
            tier("Vigenère", '🔑'),
            abbreviated_tier("One-time.", "One-time pad", '📓'),
            tier("Enigma", '💡'),
            tier("DES", '🧱'),
            tier("RSA", '🔐'),
            tier("AES", '🔒'),
            tier("ML-KEM", '💠'),
        ],
    },
    // Empires from around the world, in order of their largest land area as
    // Rein Taagepera estimated it (1978, 1979 and 1997), the figures that
    // Turchin, Adams and Hall (2006) also use, from Akkad to the British
    // Empire. The estimates are measured on atlas maps, so close pairs such as
    // Rome (5.0 million km²) and the Achaemenids (5.5) could swap under other
    // estimates. Qing and Han are left out, since Dynasties has them.
    // The page draws these tiers as sprites, each an object or building
    // the empire is known for. See web/src/sprites/.
    // Assyria is the extra tier, so only 12-tier boards show it: Akkad already
    // stands for Mesopotamia, and the boards without it keep every continent.
    Theme {
        id: "empires",
        name: "Empires",
        win_message: "You built the British Empire!",
        extra_tier: Some(2),
        tiers: &[
            tier("Akkadian", '👑'),
            tier("Mali", '🪙'),
            tier("Assyrian", '🦁'),
            tier("Inca", '🦙'),
            tier("Mughal", '🐘'),
            tier("Roman", '🦅'),
            tier("Achaemenid", '🐎'),
            tier("Umayyad", '🕌'),
            tier("Spanish", '🚢'),
            tier("Russian", '🚂'),
            tier("Mongol", '🏹'),
            tier("British", '🌍'),
        ],
    },
    // A starship's crew, from the newest cadet to the captain, as generic
    // science-fiction roles rather than any one story's. Each fact is real
    // history: where the word came from, or someone who did the job. The
    // page draws these tiers as sprites.
    Theme {
        id: "scifi",
        name: "Sci-Fi",
        win_message: "You made Captain!",
        extra_tier: Some(1),
        tiers: &[
            tier("Cadet", '🔰'),
            tier("Mechanic", '🔧'),
            tier("Medic", '🩺'),
            tier("Marine", '🪖'),
            tier("Pilot", '🚀'),
            tier("Scientist", '🧪'),
            tier("Engineer", '🔩'),
            tier("Navigator", '🧭'),
            tier("Robot", '🤖'),
            tier("Android", '🦾'),
            tier("Commander", '🏅'),
            tier("Captain", '🌟'),
        ],
    },
    // Chinese philosophers, from Laozi to Wang Yangming, the line-up of a
    // standard Chinese philosophy survey, in order of birth. Laozi's dates are
    // the Shiji's tradition, which makes him an older contemporary of
    // Confucius, and some scholars doubt he lived at all. Early dates are
    // estimates. The page draws these tiers as pixel-art portraits. See
    // web/src/sprites/chinese.rs.
    // Yang Zhu is the extra tier, so only 12-tier boards show him: no book of
    // his survives, and he's known mostly through Mencius's attacks on him.
    Theme {
        id: "chinese",
        name: "Sages",
        win_message: "You reached Wang Yangming!",
        extra_tier: Some(3),
        tiers: &[
            tier("Laozi", '🐂'),
            tier("Confucius", '🎵'),
            tier("Mozi", '🏯'),
            tier("Yang Zhu", '👤'),
            tier("Mencius", '🌱'),
            tier("Zhuangzi", '🦋'),
            tier("Xunzi", '🪵'),
            tier("Han Feizi", '🐇'),
            abbreviated_tier("Dong Zh.", "Dong Zhongshu", '🌗'),
            tier("Wang Bi", '🌑'),
            tier("Zhu Xi", '📖'),
            abbreviated_tier("Wang Yang.", "Wang Yangming", '🎍'),
        ],
    },
    // Indian philosophers, from Yajnavalkya to Ramanuja, the line-up of a
    // standard Indian philosophy survey across the schools: Vedanta, Samkhya,
    // Jain, Carvaka, Buddhist, Vaisheshika, Nyaya and Yoga. Most dates are
    // uncertain by centuries, so the order follows the usual estimates:
    // Kapila is known only from legend, Ajita was an elder of the Buddha's,
    // Kanada's sutra is put about 100 BC, and Gautama's and Patanjali's in the
    // first centuries AD, before Nagarjuna. The page draws these tiers
    // as sprites in each tradition's iconography. See web/src/sprites/.
    // Patanjali is the extra tier, so only 12-tier boards
    // show him: Yoga shares Samkhya's metaphysics, which Kapila stands for.
    Theme {
        id: "indian",
        name: "Indian",
        win_message: "You reached Ramanuja!",
        extra_tier: Some(7),
        tiers: &[
            abbreviated_tier("Yajnaval.", "Yajnavalkya", '🐄'),
            tier("Kapila", '🔢'),
            tier("Mahavira", '🐜'),
            tier("Ajita", '🧶'),
            tier("Buddha", '🪷'),
            tier("Kanada", '🌾'),
            tier("Gautama", '🔍'),
            tier("Patanjali", '🧘'),
            tier("Nagarjuna", '🐍'),
            tier("Vasubandhu", '💭'),
            tier("Shankara", '🧭'),
            tier("Ramanuja", '🙏'),
        ],
    },
    // The history of logic told through its systems, results and ideas rather
    // than its logicians, in historical order: from Aristotle's syllogism
    // through Stoic and medieval logic, Leibniz, Boole and Frege, to the crisis
    // in the foundations of mathematics and its answers in Gödel's
    // incompleteness and Turing's machine. Turing's machine settled Hilbert's
    // decision problem, the heir of Leibniz's dream of deciding any question by
    // calculation, so it closes the story. The page draws these tiers
    // as pixel-art objects. See web/src/sprites/logic.rs. Modal logic is
    // the extra tier, so only 12-tier boards show it: it branches off the main
    // line from Aristotle to Turing.
    Theme {
        id: "logic",
        name: "Logic",
        win_message: "You built a Turing machine!",
        extra_tier: Some(9),
        tiers: &[
            tier("Syllogism", '📜'),
            abbreviated_tier("Stoic.", "Stoic logic", '🔗'),
            abbreviated_tier("Supposit.", "Supposition", '💬'),
            tier("Calculemus", '🧮'),
            tier("Boolean", '💡'),
            tier("Quantifier", '🌐'),
            abbreviated_tier("Peano ax.", "Peano axioms", '🪜'),
            tier("Paradox", '💈'),
            tier("Principia", '📚'),
            tier("Modal", '🎲'),
            tier("Incomplete", '🧩'),
            tier("Computable", '💻'),
        ],
    },
    // Landmark works of fantasy, in the order they were published, from the
    // Old English Beowulf to Harry Potter. Each tier is a work, or a series
    // named for its first book, and its year is that of the edition its fact
    // is about: Beowulf's only manuscript, the Shidetang printing of Journey
    // to the West, and Galland's French Nights, the edition that brought them
    // to Europe. The page draws each tier as a pixel-art sprite of a
    // motif from the work or its tradition. See web/src/sprites/.
    // Conan is the extra tier, so only 12-tier boards show it: pulp short
    // stories are the most niche of the twelve, and the boards without it keep
    // every culture and both women authors.
    Theme {
        id: "fantasy-works",
        name: "Tales",
        win_message: "You reached Hogwarts!",
        extra_tier: Some(7),
        tiers: &[
            tier("Beowulf", '🐉'),
            abbreviated_tier("Morte.", "Morte Darthur", '🏰'),
            tier("Xiyouji", '🐒'),
            tier("Les Contes", '🧚'),
            tier("Nights", '🪔'),
            tier("Grimm", '🐺'),
            tier("Alice", '🐇'),
            tier("Conan", '🪓'),
            tier("The Hobbit", '💍'),
            tier("Fellowship", '🌋'),
            tier("Earthsea", '🌊'),
            abbreviated_tier("Harry P.", "Harry Potter", '🪄'),
        ],
    },
    // Philosophy written in Arabic in the Islamic world, from al-Kindi in
    // 9th-century Baghdad to Mulla Sadra in Safavid Shiraz, the line-up of a
    // standard course, in order of birth. Several were Persian, and
    // Maimonides was Jewish, but each wrote his major works in Arabic (the
    // Guide in Arabic set in Hebrew letters). Falsafa is Arabic for
    // philosophy. Two names are too long for small tiles, so those shorten
    // them and everywhere else shows them whole. The page draws these tiers
    // as pixel-art portraits. See web/src/sprites/arabic.rs.
    // Al-Razi is the extra tier, so only 12-tier boards show him: most of his
    // philosophy is lost, and he stands outside the line from al-Kindi
    // through al-Farabi and Ibn Sina to Ibn Rushd that the course follows.
    Theme {
        id: "arabic",
        name: "Falsafa",
        win_message: "You reached Mulla Sadra!",
        extra_tier: Some(1),
        tiers: &[
            tier("al-Kindi", '🔦'),
            tier("al-Razi", '🧪'),
            tier("al-Farabi", '🎵'),
            tier("Ibn Sina", '💊'),
            tier("al-Ghazali", '🔥'),
            tier("Ibn Tufayl", '🦌'),
            tier("Ibn Rushd", '📜'),
            tier("Maimonides", '🧭'),
            tier("Suhrawardi", '🌅'),
            tier("Ibn Arabi", '🕋'),
            abbreviated_tier("Ibn Khald.", "Ibn Khaldun", '👑'),
            abbreviated_tier("Mulla Sad.", "Mulla Sadra", '🌀'),
        ],
    },
    // Landmark works of science fiction in the order they were published,
    // from Lucian's voyage to the Moon to Liu Cixin's first contact, across
    // Greek, Latin, English, French, Russian, Polish and Chinese. The
    // page draws each tier as a pixel-art sprite of a motif from its story.
    // See web/src/sprites/.
    // Somnium is the extra tier, so only 12-tier boards show it: True History
    // already makes the trip to the Moon, and the boards without it keep both
    // women authors.
    Theme {
        id: "scifi-works",
        name: "Futures",
        win_message: "You made first contact!",
        extra_tier: Some(1),
        tiers: &[
            abbreviated_tier("True Hist.", "True History", '🌙'),
            tier("Somnium", '🔭'),
            abbreviated_tier("Blazing W.", "Blazing World", '🔥'),
            abbreviated_tier("Frankenst.", "Frankenstein", '🧟'),
            abbreviated_tier("20000 L.", "20000 Leagues", '🦑'),
            abbreviated_tier("Time Mach.", "Time Machine", '🕐'),
            tier("We", '🔢'),
            tier("Foundation", '🌌'),
            tier("Solaris", '🌊'),
            tier("Dune", '🐛'),
            abbreviated_tier("Neuroman.", "Neuromancer", '💾'),
            tier("Three-Body", '🌞'),
        ],
    },
];

/// The index of the theme with this id.
pub fn theme_index(id: &str) -> Option<usize> {
    THEMES.iter().position(|theme| theme.id == id)
}

/// The widest board any mode uses.
pub const MAX_SIZE: usize = 6;

/// A way to play: the board's size, how many of its cells are blocked, how
/// many tiles each move adds, and the rank that wins. Everything else about
/// the rules is the same on every board.
#[derive(Debug, PartialEq, Eq)]
pub struct Mode {
    /// Stable identifier, used when saving the choice and the best score.
    pub id: &'static str,
    pub name: &'static str,
    /// Cells along each side.
    pub size: usize,
    /// Cells that hold no tile and stop slides, placed at random each game.
    pub blocked: usize,
    /// Tiles added after each move that changes the board.
    pub spawns: usize,
    /// The highest rank, which wins and never merges.
    pub top_rank: u8,
}

/// Every mode. The first is the default, and the only one older saves know.
/// Bigger boards add blocked cells, more spawns and a 12th tier to stay about
/// as hard and as long as the 4x4 board.
pub const MODES: [Mode; 3] = [
    Mode {
        id: "4x4",
        name: "4×4",
        size: 4,
        blocked: 0,
        spawns: 1,
        top_rank: 11,
    },
    Mode {
        id: "5x5",
        name: "5×5",
        size: 5,
        blocked: 1,
        spawns: 2,
        top_rank: 12,
    },
    Mode {
        id: "6x6",
        name: "6×6",
        size: 6,
        blocked: 2,
        spawns: 2,
        top_rank: 12,
    },
];

/// (row, column)
pub type Cell = (usize, usize);

/// Tile ranks, with 0 for an empty cell, on a square grid of up to `MAX_SIZE`
/// cells a side. Some cells may be blocked: they never hold a tile and tiles
/// can't slide through them. Index it as `board[row][column]`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Board {
    size: usize,
    ranks: [[u8; MAX_SIZE]; MAX_SIZE],
    blocked: [[bool; MAX_SIZE]; MAX_SIZE],
}

impl Board {
    /// An empty board with no blocked cells.
    ///
    /// # Panics
    /// If the size is below 2 or above `MAX_SIZE`.
    pub fn new(size: usize) -> Self {
        assert!((2..=MAX_SIZE).contains(&size), "board size {size}");
        Board {
            size,
            ranks: [[0; MAX_SIZE]; MAX_SIZE],
            blocked: [[false; MAX_SIZE]; MAX_SIZE],
        }
    }

    /// A board holding these ranks, with no blocked cells.
    pub fn from_rows<const N: usize>(rows: [[u8; N]; N]) -> Self {
        let mut board = Board::new(N);
        for (r, row) in rows.iter().enumerate() {
            board[r].copy_from_slice(row);
        }
        board
    }

    pub fn size(&self) -> usize {
        self.size
    }

    /// Every cell, row by row, blocked or not.
    pub fn cells(&self) -> impl Iterator<Item = Cell> + use<> {
        let size = self.size;
        (0..size).flat_map(move |r| (0..size).map(move |c| (r, c)))
    }

    pub fn is_blocked(&self, (r, c): Cell) -> bool {
        self.blocked[r][c]
    }

    /// Blocks a cell, removing any tile on it.
    pub fn block(&mut self, (r, c): Cell) {
        assert!(r < self.size && c < self.size, "cell ({r}, {c})");
        self.blocked[r][c] = true;
        self.ranks[r][c] = 0;
    }

    pub fn blocked_count(&self) -> usize {
        self.cells().filter(|&cell| self.is_blocked(cell)).count()
    }

    /// Cells with no tile that aren't blocked.
    pub fn empty_cells(&self) -> Vec<Cell> {
        self.cells()
            .filter(|&(r, c)| !self.is_blocked((r, c)) && self[r][c] == 0)
            .collect()
    }

    /// The same board with every tile removed. Blocked cells stay.
    pub fn cleared(&self) -> Self {
        Board {
            ranks: [[0; MAX_SIZE]; MAX_SIZE],
            ..*self
        }
    }

    /// The highest rank on the board, or 0 if it has no tiles.
    pub fn highest(&self) -> u8 {
        self.cells().map(|(r, c)| self[r][c]).max().unwrap_or(0)
    }

    /// Whether every cell that isn't blocked can be reached from every other
    /// without crossing a blocked one.
    pub fn open_cells_connected(&self) -> bool {
        let open: Vec<Cell> = self.cells().filter(|&c| !self.is_blocked(c)).collect();
        let Some(&first) = open.first() else {
            return true;
        };
        let mut seen = [[false; MAX_SIZE]; MAX_SIZE];
        seen[first.0][first.1] = true;
        let mut stack = vec![first];
        let mut reached = 1;
        while let Some((r, c)) = stack.pop() {
            let neighbors = [
                (r.wrapping_sub(1), c),
                (r + 1, c),
                (r, c.wrapping_sub(1)),
                (r, c + 1),
            ];
            for (nr, nc) in neighbors {
                if nr < self.size && nc < self.size && !seen[nr][nc] && !self.blocked[nr][nc] {
                    seen[nr][nc] = true;
                    reached += 1;
                    stack.push((nr, nc));
                }
            }
        }
        reached == open.len()
    }
}

impl std::ops::Index<usize> for Board {
    type Output = [u8];

    fn index(&self, row: usize) -> &[u8] {
        &self.ranks[..self.size][row][..self.size]
    }
}

/// Writing a rank into a blocked cell breaks the board's rules, so only tests
/// and saved-game loading should write directly.
impl std::ops::IndexMut<usize> for Board {
    fn index_mut(&mut self, row: usize) -> &mut [u8] {
        &mut self.ranks[..self.size][row][..self.size]
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    Up,
    Down,
    Left,
    Right,
}

/// The lowest rank that earns stardust when it's made.
const FIRST_DUST_RANK: u8 = 6;

/// Stardust earned for making a tile: 1 at rank 6, doubling with each rank
/// above it, so rank 11 earns 32. Lower ranks earn nothing. A game's score is
/// the stardust earned in it, so a decent 4x4 game scores about 100.
pub fn tile_dust(rank: u8) -> u32 {
    rank.checked_sub(FIRST_DUST_RANK)
        .map_or(0, |above| 1 << above)
}

/// All the stardust that went into a tile. It took two tiles of the rank
/// below, and spawned tiles are always too low to have earned any.
fn dust_within(rank: u8) -> u32 {
    (FIRST_DUST_RANK..=rank).fold(0, |below, made| 2 * below + tile_dust(made))
}

/// The score of the game that led to this board, which its tiles alone tell.
pub fn score_of(board: &Board) -> u32 {
    board.cells().map(|(r, c)| dust_within(board[r][c])).sum()
}

/// Roughly what a best score from before December 2026 is in stardust. Scores
/// were points then: 1 for making a tile of rank 1, doubling with each rank.
/// This finds the tiles a board with that many points most likely held.
pub fn dust_from_points(points: u32) -> u32 {
    let mut left = points as u64 * 10;
    let mut dust = 0;
    for rank in (FIRST_DUST_RANK..=MAX_RANK).rev() {
        // A tile holds rank - 1 points for each unit of its size, less about
        // 0.2 because some tiles spawn at rank 2 without a merge. In tenths.
        let within = (rank as u64 * 10 - 12) << (rank - 1);
        dust += dust_within(rank) * (left / within) as u32;
        left %= within;
    }
    dust
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Slide {
    pub from: Cell,
    pub to: Cell,
    pub rank: u8,
}

#[derive(Debug)]
pub struct MoveResult {
    /// The board after the move, before new tiles spawn.
    pub board: Board,
    /// Every tile that was on the board before the move.
    pub slides: Vec<Slide>,
    pub merged: Vec<Cell>,
    /// Stardust earned by the merges.
    pub gained: u32,
}

impl MoveResult {
    pub fn changed(&self) -> bool {
        self.slides.iter().any(|slide| slide.from != slide.to)
    }
}

/// Applies a move. Each tile merges at most once, tiles of `top_rank` never
/// merge, and blocked cells stop tiles like the board's edge does.
pub fn slide(board: &Board, direction: Direction, top_rank: u8) -> MoveResult {
    let size = board.size();
    let mut result = MoveResult {
        board: board.cleared(),
        slides: Vec::new(),
        merged: Vec::new(),
        gained: 0,
    };
    for line in 0..size {
        // Cells ordered from the edge the tiles are moving toward.
        let cell_at = |i: usize| match direction {
            Direction::Up => (i, line),
            Direction::Down => (size - 1 - i, line),
            Direction::Left => (line, i),
            Direction::Right => (line, size - 1 - i),
        };
        let mut target = 0;
        let mut mergeable = false; // Can the tile just placed still accept a merge?
        for i in 0..size {
            let from = cell_at(i);
            if board.is_blocked(from) {
                // Tiles beyond a blocked cell stop against it.
                target = i + 1;
                mergeable = false;
                continue;
            }
            let rank = board[from.0][from.1];
            if rank == 0 {
                continue;
            }
            let previous = mergeable.then(|| cell_at(target - 1));
            let to = match previous {
                Some(to) if rank < top_rank && result.board[to.0][to.1] == rank => {
                    result.board[to.0][to.1] = rank + 1;
                    result.merged.push(to);
                    result.gained += tile_dust(rank + 1);
                    mergeable = false;
                    to
                }
                _ => {
                    let to = cell_at(target);
                    result.board[to.0][to.1] = rank;
                    target += 1;
                    mergeable = true;
                    to
                }
            };
            result.slides.push(Slide { from, to, rank });
        }
    }
    result
}

/// False only when every open cell is full and no neighbours can combine.
pub fn has_moves(board: &Board, top_rank: u8) -> bool {
    let size = board.size();
    board.cells().any(|(r, c)| {
        let rank = board[r][c];
        if board.is_blocked((r, c)) {
            return false;
        }
        // Blocked cells hold rank 0, so they never match a tile.
        rank == 0
            || (rank < top_rank
                && ((c + 1 < size && board[r][c + 1] == rank)
                    || (r + 1 < size && board[r + 1][c] == rank)))
    })
}

/// SplitMix64. Tile placement needs variety, not cryptographic strength.
pub(crate) struct Rng(pub(crate) u64);

impl Rng {
    pub(crate) fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    pub(crate) fn below(&mut self, limit: usize) -> usize {
        (self.next() % limit as u64) as usize
    }
}

pub struct Game {
    pub board: Board,
    /// Stardust earned in this game.
    pub score: u32,
    /// The best score on this game's mode.
    pub best: u32,
    /// The top tile has been made.
    pub won: bool,
    /// The player acknowledged the win message and kept playing.
    pub continued: bool,
    /// Moves made in this game.
    pub moves: u32,
    /// Index into `THEMES`. It always fits the mode: see `Theme::fits`.
    pub theme: usize,
    mode: &'static Mode,
    /// `THEMES`, except in tests that need a theme of their own.
    themes: &'static [Theme],
    rng: Rng,
}

impl Game {
    /// A game on the default mode.
    pub fn new(seed: u64, best: u32) -> Self {
        Self::with_mode(seed, best, &MODES[0])
    }

    /// A game on any mode. `best` is the best score on that mode.
    pub fn with_mode(seed: u64, best: u32, mode: &'static Mode) -> Self {
        let mut game = Game {
            board: Board::new(mode.size),
            score: 0,
            best,
            won: false,
            continued: false,
            moves: 0,
            theme: 0,
            mode,
            themes: &THEMES,
            rng: Rng(seed),
        };
        game.reset();
        game
    }

    pub fn mode(&self) -> &'static Mode {
        self.mode
    }

    /// Switches to another mode and starts a new game on it, with that mode's
    /// best score. The theme stays if it fits the new board, and otherwise
    /// falls back to the default, which fits every board.
    pub fn set_mode(&mut self, mode: &'static Mode, best: u32) {
        self.mode = mode;
        self.best = best;
        if !self.theme_fits(self.theme) {
            self.theme = 0;
        }
        self.reset();
    }

    /// Starts a new game, keeping the best score.
    pub fn reset(&mut self) {
        self.board = self.blocked_board();
        self.score = 0;
        self.won = false;
        self.continued = false;
        self.moves = 0;
        self.spawn();
        self.spawn();
    }

    /// An empty board with the mode's blocked cells placed at random, never
    /// cutting any open cells off from the rest.
    fn blocked_board(&mut self) -> Board {
        loop {
            let mut board = Board::new(self.mode.size);
            for _ in 0..self.mode.blocked {
                let open: Vec<Cell> = board.cells().filter(|&c| !board.is_blocked(c)).collect();
                board.block(open[self.rng.below(open.len())]);
            }
            if board.open_cells_connected() {
                return board;
            }
        }
    }

    pub fn theme(&self) -> &'static Theme {
        &self.themes[self.theme]
    }

    /// Whether the theme at this index exists and fits the current board.
    pub fn theme_fits(&self, index: usize) -> bool {
        self.themes
            .get(index)
            .is_some_and(|theme| theme.fits(self.mode))
    }

    /// Chooses a theme by index. Out-of-range values and themes that don't fit
    /// the current board are ignored, so a saved theme that doesn't fit the
    /// saved board leaves the default.
    pub fn set_theme(&mut self, index: usize) {
        if self.theme_fits(index) {
            self.theme = index;
        }
    }

    /// Themes may change before the first move, when the game is over, and
    /// while the win message shows, but not once the player is mid-game.
    pub fn can_switch_theme(&self) -> bool {
        self.moves == 0 || self.over() || self.showing_win()
    }

    /// Boards may change when themes may. Changing one starts a new game.
    pub fn can_switch_mode(&self) -> bool {
        self.can_switch_theme()
    }

    /// Themes in the theme tree may be unlocked when themes may be switched,
    /// so stardust is spent between games, when a new theme can be played.
    pub fn can_unlock(&self) -> bool {
        self.can_switch_theme()
    }

    /// Unlocks a node of the theme tree, spending its cost, if the game allows
    /// unlocking now and the node can be unlocked. Returns whether it was.
    pub fn unlock(&self, unlocks: &mut Unlocks, node: usize) -> bool {
        self.can_unlock() && unlocks.unlock(node)
    }

    /// Whether a theme, by its index, may be chosen now that the board is
    /// this one: it fits the board and it's unlocked in the theme tree. This
    /// is the one place that decides which themes a player can choose.
    pub fn theme_available(&self, index: usize, unlocks: &Unlocks) -> bool {
        self.theme_fits(index) && unlocks.theme_unlocked(self.themes[index].id)
    }

    /// Adds a tile of one of the two lowest ranks to a random empty cell.
    pub fn spawn(&mut self) -> Option<Cell> {
        let empty = self.board.empty_cells();
        if empty.is_empty() {
            return None;
        }
        let (r, c) = empty[self.rng.below(empty.len())];
        self.board[r][c] = if self.rng.below(10) == 0 { 2 } else { 1 };
        Some((r, c))
    }

    pub fn over(&self) -> bool {
        !has_moves(&self.board, self.mode.top_rank)
    }

    pub fn highest(&self) -> u8 {
        self.board.highest()
    }

    pub fn showing_win(&self) -> bool {
        self.won && !self.continued
    }

    /// Returns the move and the cells of the tiles it spawned, or None if
    /// nothing could move.
    pub fn try_move(&mut self, direction: Direction) -> Option<(MoveResult, Vec<Cell>)> {
        let result = slide(&self.board, direction, self.mode.top_rank);
        if !result.changed() {
            return None;
        }
        self.board = result.board;
        self.score += result.gained;
        self.moves += 1;
        self.best = self.best.max(self.score);
        if !self.won && self.highest() == self.mode.top_rank {
            self.won = true;
        }
        let spawned = (0..self.mode.spawns).filter_map(|_| self.spawn()).collect();
        Some((result, spawned))
    }

    /// The same game with other themes, for tests that need a theme `THEMES`
    /// doesn't have.
    #[cfg(test)]
    fn with_themes(mut self, themes: &'static [Theme]) -> Self {
        self.themes = themes;
        self.theme = 0;
        self
    }
}

#[cfg(test)]
mod tests {
    use super::Direction::*;
    use super::*;

    const T: u8 = 11;
    const FULL: [[u8; 4]; 4] = [[1, 2, 1, 2], [2, 1, 2, 1], [1, 2, 1, 2], [2, 1, 2, 1]];

    /// A bigger board with walls and two spawns, like the modes to come.
    static WALLED: Mode = Mode {
        id: "test",
        name: "Test",
        size: 6,
        blocked: 3,
        spawns: 2,
        top_rank: 11,
    };

    fn row(line: [u8; 4]) -> Board {
        Board::from_rows([line, [0; 4], [0; 4], [0; 4]])
    }

    fn slid(line: [u8; 4], direction: Direction) -> [u8; 4] {
        let board = slide(&row(line), direction, T).board;
        board[0].try_into().unwrap()
    }

    /// One row of a board where `x` marks blocked cells.
    fn walled(line: &str) -> Board {
        let mut board = Board::new(line.len());
        for (c, ch) in line.chars().enumerate() {
            match ch {
                'x' => board.block((0, c)),
                '.' => {}
                digit => board[0][c] = digit.to_digit(10).unwrap() as u8,
            }
        }
        board
    }

    fn walled_slid(line: &str, direction: Direction) -> String {
        let board = slide(&walled(line), direction, T).board;
        (0..board.size())
            .map(|c| match board[0][c] {
                _ if board.is_blocked((0, c)) => 'x',
                0 => '.',
                rank => char::from_digit(rank as u32, 10).unwrap(),
            })
            .collect()
    }

    fn count(board: &Board) -> usize {
        board.cells().filter(|&(r, c)| board[r][c] != 0).count()
    }

    fn total(board: &Board) -> u32 {
        board
            .cells()
            .map(|(r, c)| board[r][c])
            .filter(|&rank| rank != 0)
            .map(|rank| 1 << (rank - 1))
            .sum()
    }

    /// A default 12-tier theme, an 11-tier one and another 12-tier one, to test
    /// rules no theme in `THEMES` needs yet.
    static MIXED: [Theme; 3] = [
        Theme {
            id: "twelve",
            name: "Twelve",
            win_message: "You made an L!",
            extra_tier: Some(0),
            tiers: &TWELVE_TIERS,
        },
        Theme {
            id: "eleven",
            name: "Eleven",
            win_message: "You made a K!",
            extra_tier: None,
            tiers: TWELVE_TIERS.split_at(11).0,
        },
        Theme {
            id: "other",
            name: "Other",
            win_message: "You made an L!",
            extra_tier: Some(3),
            tiers: &TWELVE_TIERS,
        },
    ];

    static TWELVE_TIERS: [Tier; 12] = [
        tier("A", 'A'),
        tier("B", 'B'),
        tier("C", 'C'),
        tier("D", 'D'),
        tier("E", 'E'),
        tier("F", 'F'),
        tier("G", 'G'),
        tier("H", 'H'),
        tier("I", 'I'),
        tier("J", 'J'),
        tier("K", 'K'),
        tier("L", 'L'),
    ];

    const ELEVEN: usize = 1;

    /// The names of the tiers a board with this top rank uses, lowest first.
    fn tier_names(theme: &Theme, top_rank: u8) -> Vec<&'static str> {
        (1..=top_rank)
            .map(|rank| theme.tier(rank, top_rank).name)
            .collect()
    }

    #[test]
    fn every_theme_has_eleven_or_twelve_unique_tiers_that_fit() {
        assert_eq!(THEMES[0].id, "scale");
        assert_eq!(THEMES[1].id, "fantasy");
        assert_eq!(THEMES[2].id, "minerals");
        assert_eq!(THEMES[3].id, "fusion");
        assert_eq!(THEMES[4].id, "computing");
        assert_eq!(THEMES[5].id, "messages");
        assert_eq!(THEMES[6].id, "botany");
        assert_eq!(THEMES[7].id, "fossils");
        assert_eq!(THEMES[8].id, "hominins");
        assert_eq!(THEMES[9].id, "domestication");
        assert_eq!(THEMES[10].id, "dynasties");
        assert_eq!(THEMES[11].id, "phonemes");
        assert_eq!(THEMES[12].id, "databases");
        assert_eq!(THEMES[13].id, "indo-european");
        assert_eq!(THEMES[14].id, "theories");
        assert_eq!(THEMES[15].id, "syntax");
        assert_eq!(THEMES[16].id, "philosophers");
        assert_eq!(THEMES[17].id, "greek");
        assert_eq!(THEMES[18].id, "revolution");
        assert_eq!(THEMES[19].id, "cryptography");
        assert_eq!(THEMES[20].id, "empires");
        assert_eq!(THEMES[21].id, "scifi");
        assert_eq!(THEMES[22].id, "chinese");
        assert_eq!(THEMES[23].id, "indian");
        assert_eq!(THEMES[24].id, "logic");
        assert_eq!(THEMES[25].id, "fantasy-works");
        assert_eq!(THEMES[26].id, "arabic");
        assert_eq!(THEMES[27].id, "scifi-works");
        for theme in THEMES.iter().chain(&MIXED) {
            let count = theme.tiers.len();
            assert!(count == 11 || count == 12, "{}", theme.id);
            // Only a 12-tier theme has a tier to skip.
            assert_eq!(theme.extra_tier.is_some(), count == 12, "{}", theme.id);
            let names: std::collections::HashSet<_> = theme.tiers.iter().map(|t| t.name).collect();
            let full_names: std::collections::HashSet<_> =
                theme.tiers.iter().map(|t| t.full_name).collect();
            let glyphs: std::collections::HashSet<_> =
                theme.tiers.iter().map(|t| t.glyph).collect();
            assert_eq!(
                (names.len(), full_names.len(), glyphs.len()),
                (count, count, count)
            );
            if let Some(extra) = theme.extra_tier {
                assert!(extra < count - 1, "{}", theme.id);
            }
            for tier in theme.tiers {
                assert!(tier.name.len() <= MAX_NAME_LEN, "{}", tier.name);
                assert!(
                    tier.full_name.chars().count() <= MAX_FULL_NAME_CHARS,
                    "{}",
                    tier.full_name
                );
            }
            assert_eq!(theme.tier(1, count as u8).name, theme.tiers[0].name);
            let top = theme.tiers.last().unwrap().name;
            for rank in [11, 12].into_iter().filter(|&r| theme.supports_top_rank(r)) {
                // Every board ends on the same tier, so the win message suits all.
                assert_eq!(theme.tier(rank, rank).name, top);
            }
        }
        // A 12-tier theme fits every board, and an 11-tier one fits only
        // the boards that top out at 11, such as 4x4.
        for theme in &THEMES {
            for mode in &MODES {
                let fits = theme.tiers.len() == 12 || mode.top_rank == 11;
                assert_eq!(theme.fits(mode), fits, "{} on {}", theme.id, mode.id);
            }
            assert!(theme.fits(&MODES[0]), "{}", theme.id);
        }
        assert_eq!(THEMES[15].tiers.len(), 11); // Syntax
        let ids: std::collections::HashSet<_> = THEMES.iter().map(|t| t.id).collect();
        assert_eq!(ids.len(), THEMES.len());
        assert_eq!(THEMES[0].win_message, "You made a Universe!");
        assert_eq!(THEMES[1].win_message, "You trained a Wizard!");
        assert_eq!(THEMES[2].win_message, "You made a Diamond!");
        assert_eq!(THEMES[3].win_message, "You forged Uranium!");
        assert_eq!(THEMES[4].win_message, "You built the Internet!");
        assert_eq!(THEMES[5].win_message, "You built a Smartphone!");
        assert_eq!(THEMES[6].win_message, "You grew a Flower!");
        assert_eq!(THEMES[7].win_message, "You raised a Mammoth!");
        assert_eq!(THEMES[8].win_message, "You became human!");
        assert_eq!(THEMES[9].win_message, "You bred a Goldfish!");
        assert_eq!(THEMES[10].win_message, "You reached the Qing!");
        assert_eq!(THEMES[11].win_message, "You reached the glottis!");
        assert_eq!(THEMES[12].win_message, "You built Spanner!");
        assert_eq!(THEMES[13].win_message, "You reconstructed PIE!");
        assert_eq!(THEMES[14].win_message, "You reached Optimality!");
        assert_eq!(THEMES[15].win_message, "You found OSV!");
        assert_eq!(THEMES[16].win_message, "You reached Sartre!");
        assert_eq!(THEMES[17].win_message, "You reached Epicurus!");
        assert_eq!(THEMES[18].win_message, "You reached 18 Brumaire!");
        assert_eq!(THEMES[19].win_message, "You went post-quantum!");
        assert_eq!(THEMES[20].win_message, "You built the British Empire!");
        assert_eq!(THEMES[21].win_message, "You made Captain!");
        assert_eq!(THEMES[22].win_message, "You reached Wang Yangming!");
        assert_eq!(THEMES[23].win_message, "You reached Ramanuja!");
        assert_eq!(THEMES[24].win_message, "You built a Turing machine!");
        assert_eq!(THEMES[25].win_message, "You reached Hogwarts!");
        assert_eq!(THEMES[26].win_message, "You reached Mulla Sadra!");
        assert_eq!(THEMES[27].win_message, "You made first contact!");
        assert_eq!(theme_index("scale"), Some(0));
        assert_eq!(theme_index("fantasy"), Some(1));
        assert_eq!(theme_index("minerals"), Some(2));
        assert_eq!(theme_index("fusion"), Some(3));
        assert_eq!(theme_index("computing"), Some(4));
        assert_eq!(theme_index("messages"), Some(5));
        assert_eq!(theme_index("botany"), Some(6));
        assert_eq!(theme_index("fossils"), Some(7));
        assert_eq!(theme_index("hominins"), Some(8));
        assert_eq!(theme_index("domestication"), Some(9));
        assert_eq!(theme_index("dynasties"), Some(10));
        assert_eq!(theme_index("phonemes"), Some(11));
        assert_eq!(theme_index("databases"), Some(12));
        assert_eq!(theme_index("indo-european"), Some(13));
        assert_eq!(theme_index("theories"), Some(14));
        assert_eq!(theme_index("syntax"), Some(15));
        assert_eq!(theme_index("philosophers"), Some(16));
        assert_eq!(theme_index("greek"), Some(17));
        assert_eq!(theme_index("revolution"), Some(18));
        assert_eq!(theme_index("cryptography"), Some(19));
        assert_eq!(theme_index("empires"), Some(20));
        assert_eq!(theme_index("scifi"), Some(21));
        assert_eq!(theme_index("chinese"), Some(22));
        assert_eq!(theme_index("indian"), Some(23));
        assert_eq!(theme_index("logic"), Some(24));
        assert_eq!(theme_index("fantasy-works"), Some(25));
        assert_eq!(theme_index("arabic"), Some(26));
        assert_eq!(theme_index("scifi-works"), Some(27));
        assert_eq!(theme_index("plants"), None); // retired
        assert_eq!(theme_index("notes"), None); // retired
        assert_eq!(theme_index("nope"), None);
    }

    #[test]
    fn full_names_match_their_short_names() {
        for theme in &THEMES {
            for tier in theme.tiers {
                if tier.full_name == tier.name {
                    continue;
                }
                // Only names too long for the tiles are shortened, by cutting
                // the full name and adding a full stop.
                assert!(tier.full_name.len() > MAX_NAME_LEN, "{}", tier.full_name);
                let stem = tier.name.strip_suffix('.').expect(tier.name);
                assert!(tier.full_name.starts_with(stem), "{}", tier.name);
            }
        }
        let thinkers = &THEMES[theme_index("philosophers").unwrap()];
        let full: Vec<_> = thinkers.tiers.iter().map(|t| t.full_name).collect();
        assert_eq!(full[1], "Schopenhauer");
        assert_eq!(full[3], "Kierkegaard");
        assert_eq!(full[9], "Wittgenstein");
        assert_eq!(thinkers.tiers[9].name, "Wittgen.");
        let falsafa = &THEMES[theme_index("arabic").unwrap()];
        assert_eq!(falsafa.tiers[10].full_name, "Ibn Khaldun");
        assert_eq!(falsafa.tiers[11].full_name, "Mulla Sadra");
        assert_eq!(THEMES[0].tiers[0].full_name, "Atom");
    }

    #[test]
    fn eleven_tier_boards_keep_the_tiers_they_had() {
        let before = [
            "Atom|Cell|Flea|Mouse|Human|Whale|Mountain|Planet|Star|Galaxy|Universe",
            "Bard|Rogue|Fighter|Ranger|Monk|Barbarian|Druid|Cleric|Warlock|Paladin|Wizard",
            "Graphite|Talc|Gypsum|Calcite|Fluorite|Apatite|Feldspar|Quartz|Topaz|Corundum|Diamond",
            "Quark|Proton|Hydrogen|Helium|Carbon|Oxygen|Neon|Silicon|Iron|Gold|Uranium",
            "Transistor|Logic gate|Adder|ALU|CPU|Opcode|Assembly|Compiler|OS|App|Internet",
            "Cave art|Cuneiform|Alphabet|Paper|Printing|Telegraph|Telephone|Radio|Television|Satellite|Smartphone",
            "Algae|Liverwort|Clubmoss|Fern|Horsetail|Seed fern|Moss|Conifer|Cycad|Ginkgo|Flower",
            "Trilobite|Anomalo.|Placoderm|Tiktaalik|Dimetrodon|Ichthyo.|Stegosaur|Archaeop.|Tyranno.|Smilodon|Mammoth",
            "Toumaï|Orrorin|Ardipith.|Australop.|Paranth.|H. habilis|H. erectus|H. antec.|Neandert.|H. naledi|H. sapiens",
            "Dog|Sheep|Cattle|Pig|Cat|Llama|Silkworm|Horse|Chicken|Dromedary|Goldfish",
            "Shang|Zhou|Qin|Han|Jin|Sui|Tang|Song|Yuan|Ming|Qing",
            "Bilabial|Lip-teeth|Dental|Alveolar|Post-ridge|Retroflex|Palatal|Velar|Uvular|Pharyngeal|Glottal",
            "Punch card|IDS|IMS|System R|Oracle|Postgres|MySQL|SQLite|Bigtable|MongoDB|Spanner",
            "Albanian|Slavonic|Tocharian|Armenian|Irish|Gothic|Latin|Indo-Aryan|Greek|Hittite|PIE",
            "Panini|Comparison|Grimm|Neogrammar|Saussure|Prague|Sapir|Bloomfield|Generative|Labov|Optimality",
            "SubjAffix|QParticle|Evidential|SOV|Clusivity|Ergative|NoProDrop|NounClass|VOS|OVS|OSV",
            "Hegel|Schopen.|Kierke.|Marx|Nietzsche|Frege|Husserl|Russell|Wittgen.|Heidegger|Sartre",
            "Thales|Anaximan.|Pythagoras|Heraclitus|Parmenides|Zeno|Socrates|Democritus|Plato|Aristotle|Epicurus",
            "Estates|Tennis.|Bastille|Rights.|Varennes|Republic|Regicide|Terror|Thermidor|Directory|Brumaire",
            "Atbash|Caesar|al-Kindi|Alberti|Vigenère|One-time.|Enigma|DES|RSA|AES|ML-KEM",
            "Akkadian|Mali|Inca|Mughal|Roman|Achaemenid|Umayyad|Spanish|Russian|Mongol|British",
            "Cadet|Medic|Marine|Pilot|Scientist|Engineer|Navigator|Robot|Android|Commander|Captain",
            "Laozi|Confucius|Mozi|Mencius|Zhuangzi|Xunzi|Han Feizi|Dong Zh.|Wang Bi|Zhu Xi|Wang Yang.",
            "Yajnaval.|Kapila|Mahavira|Ajita|Buddha|Kanada|Gautama|Nagarjuna|Vasubandhu|Shankara|Ramanuja",
            "Syllogism|Stoic.|Supposit.|Calculemus|Boolean|Quantifier|Peano ax.|Paradox|Principia|Incomplete|Computable",
            "Beowulf|Morte.|Xiyouji|Les Contes|Nights|Grimm|Alice|The Hobbit|Fellowship|Earthsea|Harry P.",
            "al-Kindi|al-Farabi|Ibn Sina|al-Ghazali|Ibn Tufayl|Ibn Rushd|Maimonides|Suhrawardi|Ibn Arabi|Ibn Khald.|Mulla Sad.",
            "True Hist.|Blazing W.|Frankenst.|20000 L.|Time Mach.|We|Foundation|Solaris|Dune|Neuroman.|Three-Body",
        ];
        assert_eq!(before.len(), THEMES.len()); // zip would skip a missing theme
        for (theme, before) in THEMES.iter().zip(before) {
            let names = tier_names(theme, 11);
            assert_eq!(names.join("|"), before, "{}", theme.id);
            // An 11-tier theme has no tier to skip and no 12-tier boards.
            let Some(extra) = theme.extra_tier else {
                assert_eq!(theme.tiers.len(), 11, "{}", theme.id);
                continue;
            };
            let all = tier_names(theme, 12);
            assert_eq!(all, theme.tiers.iter().map(|t| t.name).collect::<Vec<_>>());
            assert!(!names.contains(&theme.tiers[extra].name), "{}", theme.id);
        }
    }

    #[test]
    fn tier_index_skips_the_extra_tier_only_on_eleven_tier_boards() {
        let scale = &THEMES[0]; // Virus, its extra tier, is second.
        assert_eq!(scale.extra_tier, Some(1));
        assert_eq!((scale.tier_index(1, 11), scale.tier_index(2, 11)), (0, 2));
        assert_eq!((scale.tier_index(1, 12), scale.tier_index(2, 12)), (0, 1));
        assert_eq!(scale.tier_index(11, 11), 11);
        assert_eq!(scale.tier(2, 12).name, "Virus");
    }

    #[test]
    fn eleven_tier_themes_use_every_tier_in_order() {
        let eleven = &MIXED[ELEVEN];
        for rank in 1..=11 {
            assert_eq!(eleven.tier_index(rank, 11), rank as usize - 1);
        }
        assert_eq!(tier_names(eleven, 11).join(""), "ABCDEFGHIJK");
        assert_eq!(eleven.tier(11, 11).name, "K");
    }

    #[test]
    fn eleven_tier_themes_fit_only_eleven_tier_boards() {
        let (twelve, eleven) = (&MIXED[0], &MIXED[ELEVEN]);
        assert!(eleven.supports_top_rank(11));
        assert!(!eleven.supports_top_rank(12));
        assert!(twelve.supports_top_rank(11) && twelve.supports_top_rank(12));
        for top_rank in [0, 10, 13] {
            assert!(!eleven.supports_top_rank(top_rank));
            assert!(!twelve.supports_top_rank(top_rank));
        }
        assert!(eleven.fits(&MODES[0]));
        assert!(!eleven.fits(&MODES[1]));
        assert!(!eleven.fits(&MODES[2]));
        assert!(eleven.fits(&WALLED)); // 11 tiers, whatever its size
        // The default theme must fit every board, since others fall back to it.
        assert!(MODES.iter().all(|mode| THEMES[0].fits(mode)));
    }

    #[test]
    fn themes_that_dont_fit_the_board_cant_be_chosen() {
        for mode in &MODES[1..] {
            let mut game = Game::with_mode(1, 0, mode).with_themes(&MIXED);
            assert!(!game.theme_fits(ELEVEN));
            assert!(!game.theme_fits(MIXED.len()));
            game.set_theme(ELEVEN);
            assert_eq!(game.theme, 0);
            // Unlocking it doesn't make it available.
            assert!(!game.theme_available(ELEVEN, &Unlocks::every_theme()));
            assert!(game.theme_available(2, &Unlocks::every_theme()));
        }
        // On a 4x4 board it can.
        let mut game = Game::new(1, 0).with_themes(&MIXED);
        assert!(game.theme_fits(ELEVEN));
        assert!(game.theme_available(ELEVEN, &Unlocks::every_theme()));
        game.set_theme(2);
        game.set_theme(ELEVEN);
        assert_eq!(game.theme().id, "eleven");
    }

    #[test]
    fn changing_to_a_board_the_theme_doesnt_fit_falls_back_to_the_default() {
        let mut game = Game::new(1, 0).with_themes(&MIXED);
        game.set_theme(ELEVEN);
        game.board = row([1, 1, 0, 0]);
        game.try_move(Left);
        game.set_mode(&MODES[1], 40);
        assert_eq!((game.theme, game.mode().id), (0, "5x5"));
        assert_eq!((game.moves, game.best), (0, 40)); // still a new game
        // A theme that fits stays.
        game.set_theme(2);
        game.set_mode(&MODES[2], 0);
        assert_eq!(game.theme, 2);
        game.set_mode(&MODES[0], 0);
        assert_eq!(game.theme, 2);
    }

    #[test]
    fn loading_a_theme_that_doesnt_fit_the_saved_board_falls_back() {
        // Loading the board, then the theme.
        let mut game = Game::with_mode(1, 0, &MODES[2]).with_themes(&MIXED);
        game.set_theme(ELEVEN);
        assert_eq!(game.theme, 0);
        // The page sets the theme on the default board, then restores the board.
        let mut game = Game::new(1, 0).with_themes(&MIXED);
        game.set_theme(ELEVEN);
        game.set_mode(&MODES[1], 0);
        assert_eq!(game.theme, 0);
        // Saved on a board it fits, it loads.
        let mut game = Game::with_mode(1, 0, &MODES[0]).with_themes(&MIXED);
        game.set_theme(ELEVEN);
        assert_eq!(game.theme, ELEVEN);
    }

    #[test]
    fn modes_are_playable() {
        assert_eq!(MODES[0].id, "4x4");
        assert_eq!(
            (MODES[0].size, MODES[0].blocked, MODES[0].spawns),
            (4, 0, 1)
        );
        assert_eq!(MODES[0].top_rank, 11);
        for mode in MODES.iter().chain([&WALLED]) {
            assert!((2..=MAX_SIZE).contains(&mode.size), "{}", mode.id);
            assert!(mode.spawns >= 1, "{}", mode.id);
            // Room for both starting tiles and at least a few more.
            assert!(mode.blocked + 4 <= mode.size * mode.size, "{}", mode.id);
            // Themes have tiers for 11- and 12-tier boards.
            assert!((11..=MAX_RANK).contains(&mode.top_rank), "{}", mode.id);
        }
        let ids: std::collections::HashSet<_> = MODES.iter().map(|m| m.id).collect();
        assert_eq!(ids.len(), MODES.len());
        let five = &MODES[1];
        assert_eq!(five.id, "5x5");
        assert_eq!(
            (five.size, five.blocked, five.spawns, five.top_rank),
            (5, 1, 2, 12)
        );
        let six = &MODES[2];
        assert_eq!(six.id, "6x6");
        assert_eq!(
            (six.size, six.blocked, six.spawns, six.top_rank),
            (6, 2, 2, 12)
        );
    }

    #[test]
    fn theme_switch_rule() {
        let mut game = Game::new(1, 0);
        assert!(game.can_switch_theme()); // before the first move
        game.board = row([1, 1, 0, 0]);
        game.try_move(Left);
        assert_eq!(game.moves, 1);
        assert!(!game.can_switch_theme()); // mid-game

        game.board = Board::from_rows(FULL); // game over
        assert!(game.can_switch_theme());

        game.board = row([T - 1, T - 1, 0, 0]);
        game.try_move(Left);
        assert!(game.showing_win());
        assert!(game.can_switch_theme());
        game.continued = true; // chose to keep playing
        assert!(!game.can_switch_theme());

        game.reset();
        assert_eq!(game.moves, 0);
        assert!(game.can_switch_theme());
    }

    #[test]
    fn themes_unlock_only_when_they_can_be_switched() {
        let fusion = tree::node_index("fusion").unwrap();
        let rich = || {
            let mut unlocks = Unlocks::new();
            unlocks.earn(1000);
            unlocks
        };
        let mut game = Game::new(1, 0);
        // Before the first move.
        assert!(game.can_unlock());
        let mut unlocks = rich();
        assert!(game.unlock(&mut unlocks, fusion));
        assert!(unlocks.is_unlocked(fusion));
        assert!(!game.unlock(&mut unlocks, fusion), "already unlocked");

        // Mid-game, nothing is spent.
        game.board = row([1, 1, 0, 0]);
        game.try_move(Left);
        assert!(!game.can_unlock());
        let mut unlocks = rich();
        assert!(!game.unlock(&mut unlocks, fusion));
        assert!(!unlocks.is_unlocked(fusion));
        assert_eq!(unlocks.dust(), 1000);

        // Game over.
        game.board = Board::from_rows(FULL);
        assert!(game.can_unlock());
        assert!(game.unlock(&mut rich(), fusion));

        // While the win message shows, but not once play continues.
        game.board = row([T - 1, T - 1, 0, 0]);
        game.try_move(Left);
        assert!(game.showing_win());
        assert!(game.unlock(&mut rich(), fusion));
        game.continued = true;
        assert!(!game.can_unlock());
        assert!(!game.unlock(&mut rich(), fusion));

        // The rule is always the theme switching rule.
        game.reset();
        assert_eq!(game.can_unlock(), game.can_switch_theme());
    }

    #[test]
    fn switching_keeps_board_and_score() {
        let mut game = Game::new(1, 0);
        game.board = row([3, 2, 0, 0]);
        game.score = 77;
        let board = game.board;
        for theme in (0..THEMES.len()).rev() {
            game.set_theme(theme);
            assert_eq!(game.theme, theme);
        }
        assert_eq!((game.board, game.score), (board, 77));
        game.set_theme(99);
        assert_eq!(game.theme, 0);
    }

    #[test]
    fn locked_themes_are_not_available() {
        let game = Game::new(1, 0);
        let mut unlocks = Unlocks::new();
        for theme in 0..THEMES.len() {
            assert_eq!(game.theme_available(theme, &unlocks), theme == 0);
        }
        unlocks.earn(1000);
        let fantasy = tree::node_index("fantasy").unwrap();
        assert!(unlocks.unlock(fantasy));
        assert!(game.theme_available(theme_index("fantasy").unwrap(), &unlocks));
        assert!(!game.theme_available(theme_index("minerals").unwrap(), &unlocks));
        assert!(!game.theme_available(THEMES.len(), &unlocks));
    }

    #[test]
    fn switching_mode_starts_a_new_game_with_its_best() {
        let mut game = Game::new(1, 50);
        game.set_theme(2);
        game.board = row([1, 1, 0, 0]);
        game.try_move(Left);
        game.set_mode(&WALLED, 900);
        assert_eq!(game.mode(), &WALLED);
        assert_eq!((game.board.size(), game.board.blocked_count()), (6, 3));
        assert_eq!((game.score, game.best, game.moves), (0, 900, 0));
        assert_eq!(count(&game.board), 2);
        assert_eq!(game.theme, 2);
    }

    #[test]
    fn values_double_up_the_hierarchy() {
        for rank in 1..=MAX_RANK {
            assert_eq!(tile_dust(rank), 2u32.pow(rank as u32 - 1) / 32);
        }
    }

    #[test]
    fn slides_to_wall() {
        assert_eq!(slid([0, 0, 3, 0], Left), [3, 0, 0, 0]);
    }

    #[test]
    fn merges_same_tiles() {
        assert_eq!(slid([1, 1, 0, 0], Left), [2, 0, 0, 0]);
    }

    #[test]
    fn merges_across_a_gap() {
        assert_eq!(slid([1, 0, 0, 1], Left), [2, 0, 0, 0]);
    }

    #[test]
    fn different_tiles_do_not_merge() {
        assert_eq!(slid([1, 2, 1, 2], Left), [1, 2, 1, 2]);
    }

    #[test]
    fn tile_merges_only_once_per_move() {
        assert_eq!(slid([1, 1, 2, 0], Left), [2, 2, 0, 0]);
        assert_eq!(slid([2, 1, 1, 0], Left), [2, 2, 0, 0]);
    }

    #[test]
    fn four_of_a_kind_make_two_pairs() {
        assert_eq!(slid([1, 1, 1, 1], Left), [2, 2, 0, 0]);
    }

    #[test]
    fn three_merge_nearest_the_wall() {
        assert_eq!(slid([1, 1, 1, 0], Left), [2, 1, 0, 0]);
        assert_eq!(slid([1, 1, 1, 0], Right), [0, 0, 1, 2]);
    }

    #[test]
    fn top_tiles_do_not_merge() {
        assert_eq!(slid([T, T, 0, 0], Left), [T, T, 0, 0]);
    }

    #[test]
    fn making_the_top_tile() {
        assert_eq!(slid([T - 1, T - 1, 0, 0], Left), [T, 0, 0, 0]);
    }

    #[test]
    fn the_top_rank_comes_from_the_caller() {
        let board = row([4, 4, 0, 0]);
        assert_eq!(slide(&board, Left, 4).board, board);
        assert_eq!(slide(&board, Left, 5).board, row([5, 0, 0, 0]));
        assert!(!has_moves(&Board::from_rows([[4, 4], [1, 2]]), 4));
        assert!(has_moves(&Board::from_rows([[4, 4], [1, 2]]), 5));
    }

    #[test]
    fn all_directions() {
        let board = Board::from_rows([[0, 0, 0, 0], [0, 1, 0, 0], [0, 1, 0, 0], [0, 0, 0, 0]]);
        assert_eq!(slide(&board, Up, T).board[0][1], 2);
        assert_eq!(slide(&board, Down, T).board[3][1], 2);
        let left = slide(&board, Left, T).board;
        assert_eq!((left[1][0], left[2][0]), (1, 1));
        let right = slide(&board, Right, T).board;
        assert_eq!((right[1][3], right[2][3]), (1, 1));
    }

    #[test]
    fn blocked_cells_stop_tiles_like_an_edge() {
        assert_eq!(walled_slid("..x.3", Left), "..x3.");
        assert_eq!(walled_slid("3.x..", Right), ".3x..");
        assert_eq!(walled_slid(".2x2.", Left), "2.x2.");
        assert_eq!(walled_slid("1.x.1", Right), ".1x.1");
        assert_eq!(walled_slid("11x11", Left), "2.x2.");
        assert_eq!(walled_slid("x111.", Left), "x21..");
        assert_eq!(walled_slid("1x1x1", Left), "1x1x1");
    }

    #[test]
    fn tiles_never_merge_through_a_blocked_cell() {
        assert!(!slide(&walled("1x1.."), Left, T).changed());
        assert!(!has_moves(&walled_full_board(), T));
    }

    /// A full 3x3 board with no pairs except across its blocked centre.
    fn walled_full_board() -> Board {
        let mut board = Board::from_rows([[1, 2, 1], [3, 0, 3], [1, 2, 1]]);
        board.block((1, 1));
        board
    }

    #[test]
    fn blocked_cells_move_in_every_direction() {
        let mut board = Board::from_rows([[0, 0, 0], [0, 0, 0], [0, 1, 0]]);
        board.block((1, 1));
        assert_eq!(slide(&board, Up, T).board[2][1], 1);
        assert!(!slide(&board, Up, T).changed());
        assert_eq!(slide(&board, Left, T).board[2][0], 1);
        assert!(slide(&board, Left, T).board.is_blocked((1, 1)));
    }

    #[test]
    fn open_cells_must_stay_connected() {
        let mut board = Board::new(3);
        board.block((0, 1));
        assert!(board.open_cells_connected());
        board.block((1, 0)); // cuts off the corner
        assert!(!board.open_cells_connected());
    }

    #[test]
    fn new_games_place_the_modes_blocked_cells() {
        for seed in 0..200 {
            let game = Game::with_mode(seed, 0, &WALLED);
            let board = &game.board;
            assert_eq!(board.size(), 6);
            assert_eq!(board.blocked_count(), 3);
            assert!(board.open_cells_connected());
            assert_eq!(count(board), 2);
        }
        let game = Game::new(1, 0);
        assert_eq!((game.board.size(), game.board.blocked_count()), (4, 0));
    }

    #[test]
    fn blocked_cells_vary_between_games() {
        let walls = |seed| {
            let game = Game::with_mode(seed, 0, &WALLED);
            game.board
                .cells()
                .filter(|&c| game.board.is_blocked(c))
                .collect::<Vec<_>>()
        };
        assert_ne!(walls(1), walls(2));
    }

    #[test]
    fn score_is_stardust_from_merges_of_rank_six_and_up() {
        let board = Board::from_rows([[5, 5, 6, 6], [10, 10, 1, 1], [0; 4], [0; 4]]);
        // Rank 6 earns 1, rank 7 earns 2, rank 11 earns 32 and rank 2 nothing.
        assert_eq!(slide(&board, Left, T).gained, 1 + 2 + 32);
        assert_eq!(slide(&row([1, 1, 4, 4]), Left, T).gained, 0);
    }

    /// Plays a whole game without much thought, and returns it with the points
    /// it would have scored before scores were stardust.
    fn played(seed: u64, mode: &'static Mode) -> (Game, u32) {
        let mut game = Game::with_mode(seed, 0, mode);
        let mut points = 0;
        while let Some((result, _)) = [Down, Left, Right, Up]
            .into_iter()
            .find_map(|direction| game.try_move(direction))
        {
            let made = result.merged.iter().map(|&(r, c)| result.board[r][c]);
            points += made.map(|rank| 1 << (rank - 1)).sum::<u32>();
        }
        (game, points)
    }

    #[test]
    fn a_board_tells_its_score() {
        for seed in 0..60 {
            for mode in &MODES {
                let (game, _) = played(seed, mode);
                assert_eq!(score_of(&game.board), game.score);
            }
        }
        assert_eq!(score_of(&row([5, 6, 7, 11])), 1 + 4 + 192);
    }

    #[test]
    fn old_best_scores_convert_to_about_the_same_game() {
        // These games are weak, which is where it's least exact.
        let games = 200;
        let (mut converted, mut scored) = (0, 0);
        for seed in 0..games {
            let (game, points) = played(seed, &MODES[0]);
            converted += dust_from_points(points);
            scored += game.score;
        }
        assert!(converted.abs_diff(scored) < 4 * games as u32);
        // Making only a rank 11 tile, from tiles that all spawned at rank 1.
        assert!((192..=196).contains(&dust_from_points(10 * 1024)));
        assert_eq!(dust_from_points(0), 0);
        dust_from_points(u32::MAX); // Doesn't overflow.
    }

    #[test]
    fn blocked_move_is_unchanged() {
        assert!(!slide(&row([1, 2, 3, 4]), Left, T).changed());
        assert!(!slide(&row([T, T, 0, 0]), Left, T).changed());
    }

    #[test]
    fn empty_cell_means_moves() {
        let mut board = Board::from_rows(FULL);
        board[2][2] = 0;
        assert!(has_moves(&board, T));
    }

    #[test]
    fn a_blocked_cell_is_not_an_empty_one() {
        let mut board = Board::from_rows(FULL);
        board.block((2, 2));
        assert!(!has_moves(&board, T));
        assert!(board.empty_cells().is_empty());
    }

    #[test]
    fn full_board_without_pairs_is_over() {
        // Every diagonal in FULL matches, so diagonal pairs don't count either.
        assert!(!has_moves(&Board::from_rows(FULL), T));
    }

    #[test]
    fn horizontal_and_vertical_pairs_keep_playing() {
        let mut board = Board::from_rows(FULL);
        board[3][3] = board[3][2];
        assert!(has_moves(&board, T));
        let mut board = Board::from_rows(FULL);
        board[3][3] = board[2][3];
        assert!(has_moves(&board, T));
    }

    #[test]
    fn adjacent_top_tiles_do_not_count_as_a_move() {
        let mut board = Board::from_rows(FULL);
        board[0][0] = T;
        board[0][1] = T;
        board[1][0] = 3;
        board[1][1] = 4;
        assert!(!has_moves(&board, T));
    }

    #[test]
    fn new_game_starts_with_two_tiles() {
        assert_eq!(count(&Game::new(1, 0).board), 2);
    }

    #[test]
    fn spawns_only_the_two_lowest_tiers_mostly_the_lowest() {
        let mut game = Game::new(1, 0);
        let (mut lowest, mut second) = (0, 0);
        for _ in 0..2000 {
            game.board = Board::new(4);
            let (r, c) = game.spawn().unwrap();
            match game.board[r][c] {
                1 => lowest += 1,
                2 => second += 1,
                other => panic!("spawned rank {other}"),
            }
        }
        assert!(second > 0);
        assert!(lowest > second * 5);
    }

    #[test]
    fn spawns_never_land_on_blocked_cells() {
        let mut game = Game::new(1, 0);
        for _ in 0..200 {
            game.board = Board::new(4);
            for c in 0..4 {
                game.board.block((0, c));
            }
            let (r, _) = game.spawn().unwrap();
            assert_ne!(r, 0);
        }
    }

    #[test]
    fn move_spawns_one_tile_and_scores() {
        let mut game = Game::new(1, 0);
        game.board = row([6, 6, 0, 0]);
        let (_, spawned) = game.try_move(Left).unwrap();
        assert_eq!(spawned.len(), 1);
        assert_eq!((game.score, game.best), (2, 2));
        assert_eq!(count(&game.board), 2);
    }

    #[test]
    fn moves_spawn_as_many_tiles_as_the_mode_says() {
        let mut game = Game::with_mode(1, 0, &WALLED);
        game.board = Board::new(6);
        game.board[0][1] = 1;
        let (_, spawned) = game.try_move(Left).unwrap();
        assert_eq!(spawned.len(), 2);
        assert_ne!(spawned[0], spawned[1]);
        assert_eq!(count(&game.board), 3);
    }

    #[test]
    fn spawns_stop_when_the_board_fills() {
        static TINY: Mode = Mode {
            id: "tiny",
            name: "Tiny",
            size: 2,
            blocked: 0,
            spawns: 2,
            top_rank: 11,
        };
        let mut game = Game::with_mode(1, 0, &TINY);
        game.board = Board::from_rows([[0, 1], [2, 3]]);
        let (_, spawned) = game.try_move(Left).unwrap();
        assert_eq!(spawned, [(0, 1)]); // the only empty cell
    }

    #[test]
    fn blocked_move_spawns_nothing() {
        let mut game = Game::new(1, 0);
        game.board = row([1, 2, 3, 4]);
        assert!(game.try_move(Left).is_none());
        assert_eq!(count(&game.board), 4);
    }

    #[test]
    fn win_then_continue() {
        let mut game = Game::new(1, 0);
        game.board = row([T - 1, T - 1, 0, 0]);
        game.try_move(Left);
        assert!(game.showing_win());
        game.continued = true;
        assert!(!game.showing_win());
        game.board = row([T, 1, 1, 0]);
        game.try_move(Left);
        assert!(!game.showing_win());
    }

    #[test]
    fn new_game_keeps_best_and_resets_the_rest() {
        let mut game = Game::new(1, 0);
        game.board = row([T - 1, T - 1, 0, 0]);
        game.try_move(Left);
        let best = game.best;
        game.reset();
        assert_eq!((game.score, game.best, game.won), (0, best, false));
    }

    #[test]
    fn random_games_preserve_invariants_and_end() {
        let modes: Vec<&Mode> = MODES.iter().chain([&WALLED]).collect();
        for (seed, &mode) in (0..50).flat_map(|seed| modes.iter().map(move |m| (seed, m))) {
            let mut game = Game::with_mode(seed, 0, mode);
            let walls = game.board.cleared();
            let mut chooser = Rng(seed);
            let mut moves = 0;
            while !game.over() {
                moves += 1;
                assert!(moves < 100_000, "seed {seed} did not finish");
                let before = total(&game.board);
                let direction = [Up, Down, Left, Right][chooser.below(4)];
                if let Some((result, spawned)) = game.try_move(direction) {
                    // Merging conserves total value, so only spawns add to it.
                    assert_eq!(total(&result.board), before);
                    assert!(!spawned.is_empty() && spawned.len() <= mode.spawns);
                    for (r, c) in spawned {
                        assert!(matches!(game.board[r][c], 1 | 2));
                    }
                }
                assert_eq!(game.board.cleared(), walls, "blocked cells never move");
            }
            let open = mode.size * mode.size - mode.blocked;
            assert_eq!(count(&game.board), open);
        }
    }
}
