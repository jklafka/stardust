//! The rules of the game, independent of the terminal.

mod facts;
pub mod tetris;
pub mod tree;

use tree::Unlocks;

pub struct Tier {
    /// Short enough for the terminal's tiles: at most `MAX_NAME_LEN` bytes.
    pub name: &'static str,
    /// The whole name, for places with more room: the web page and the
    /// terminal's panel. The same as `name` unless the name is abbreviated,
    /// such as "Schopen." for "Schopenhauer". At most `MAX_FULL_NAME_CHARS`.
    pub full_name: &'static str,
    pub glyph: char,
    /// xterm-256 background.
    pub bg: u8,
    /// xterm-256 foreground.
    pub fg: u8,
}

const fn tier(name: &'static str, glyph: char, bg: u8, fg: u8) -> Tier {
    abbreviated_tier(name, name, glyph, bg, fg)
}

/// A tier whose name is too long for the terminal's tiles, so they show `name`
/// and roomier places show `full_name`.
const fn abbreviated_tier(
    name: &'static str,
    full_name: &'static str,
    glyph: char,
    bg: u8,
    fg: u8,
) -> Tier {
    Tier {
        name,
        full_name,
        glyph,
        bg,
        fg,
    }
}

/// The longest tier name, in bytes, so it fits the terminal's 4x4 tiles.
pub const MAX_NAME_LEN: usize = 10;

/// The longest full tier name, in characters, so it fits the terminal's panel.
pub const MAX_FULL_NAME_CHARS: usize = 13;

/// No theme has more tiers than this, and no board's top rank is higher.
pub const MAX_RANK: u8 = 12;

/// A set of names, glyphs and colors for the tiles. Themes change only how the
/// game looks: rules, scoring and tile ranks are the same in every theme.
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
    /// One short, true fact about each tier, in tier order. The web version
    /// shows them so a theme can teach something.
    pub facts: &'static [&'static str],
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

    /// The index into `tiers` and `facts` of a rank from 1 to `top_rank`, on a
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

    /// The fact for a rank from 1 to `top_rank`.
    pub fn fact(&self, rank: u8, top_rank: u8) -> &'static str {
        self.facts[self.tier_index(rank, top_rank)]
    }

    /// The tiers a board with this top rank uses, lowest first.
    pub fn tiers_for(&self, top_rank: u8) -> impl Iterator<Item = &Tier> {
        (1..=top_rank).map(move |rank| self.tier(rank, top_rank))
    }
}

/// The longest fact, in characters, so it fits in two or three lines on a phone.
pub const MAX_FACT_CHARS: usize = 90;

/// Every theme. The first is the default.
pub const THEMES: [Theme; 26] = [
    // The web version draws these tiers as sprites. See web/src/sprites/.
    Theme {
        id: "scale",
        name: "Scale",
        win_message: "You made a Universe!",
        extra_tier: Some(1),
        tiers: &[
            tier("Atom", '🔬', 252, 16),
            tier("Virus", '🧬', 193, 16),
            tier("Cell", '🦠', 225, 16),
            tier("Flea", '🦗', 223, 16),
            tier("Mouse", '🐁', 151, 16),
            tier("Human", '🧍', 117, 16),
            tier("Whale", '🐋', 30, 231),
            tier("Mountain", '🗻', 209, 16),
            tier("Planet", '🌍', 17, 231),
            tier("Star", '⭐', 54, 231),
            tier("Galaxy", '🌀', 61, 231),
            tier("Universe", '🌌', 220, 16),
        ],
        facts: &[
            "Typical atoms are 0.1 to 0.5 nanometers wide, too small to see with a light microscope.",
            "Most are 20 to 300 nanometers wide, small enough to pass filters that stop bacteria.",
            "A human red blood cell is about 7 to 8 micrometers across, a tenth the width of a hair.",
            "Only a few millimeters long, it can jump many times its own body length.",
            "It weighs about 20 grams yet can squeeze through a gap about a centimeter wide.",
            "You're made of roughly 30 trillion cells, and you host about as many bacteria.",
            "Blue whales reach about 30 meters long, the largest animals known to have ever lived.",
            "Mount Everest rises 8,849 meters above sea level, higher than any other summit on Earth.",
            "Earth is about 12,700 km wide, and Jupiter, the largest planet, is about 11 times wider.",
            "About 109 Earths would fit side by side across the Sun, which is a fairly average star.",
            "Light takes about 100,000 years to cross the Milky Way, home to over 100 billion stars.",
            "The observable universe is about 93 billion light-years across, and it is still expanding.",
        ],
    },
    // The web version draws these tiers as sprites. See web/src/sprites/.
    Theme {
        id: "fantasy",
        name: "Fantasy",
        win_message: "You trained a Wizard!",
        extra_tier: Some(9),
        tiers: &[
            tier("Bard", '🎻', 187, 16),
            tier("Rogue", '🥷', 109, 16),
            tier("Fighter", '🤺', 60, 231),
            tier("Ranger", '🏹', 180, 16),
            tier("Monk", '🥋', 30, 231),
            tier("Barbarian", '🪓', 24, 231),
            tier("Druid", '🌿', 222, 16),
            tier("Cleric", '📿', 132, 231),
            tier("Warlock", '💀', 139, 16),
            tier("Sorcerer", '🔮', 189, 16),
            tier("Paladin", '🏰', 88, 231),
            tier("Wizard", '🧙', 229, 16),
        ],
        facts: &[
            "In Celtic lands, they trained for years to keep history and family lines in verse.",
            "Tudor laws named vagrants this; they could be whipped or burned through the ear.",
            "The oldest known European fencing manual, Royal Armouries Ms. I.33, dates to about 1300.",
            "In medieval England, they patrolled the edges of royal forests, guarding the king's game.",
            "China's Shaolin Temple, founded around 495 CE, became famous for its martial arts.",
            "Ancient Greeks called non-Greek speakers barbaroi, as their speech sounded like 'bar-bar'.",
            "Julius Caesar wrote that Celtic priests trained up to 20 years, learning verse by heart.",
            "It shares a Latin root with 'clerk', since medieval clergy were often the literate few.",
            "From Old English wærloga, meaning 'oath-breaker', not from any word for magic.",
            "From Old French sorcier, from Latin sors, 'lot' or 'fate': once, someone who cast lots.",
            "The word first meant Charlemagne's twelve legendary peers, like Roland, in medieval epics.",
            "The word first meant a wise man or sage, from Middle English 'wys', meaning wise.",
        ],
    },
    // The web version draws these tiers as sprites too. The middle tiers are
    // the Mohs hardness scale, between the softest and hardest forms of carbon.
    Theme {
        id: "minerals",
        name: "Minerals",
        win_message: "You made a Diamond!",
        extra_tier: Some(10),
        tiers: &[
            tier("Graphite", '🪨', 247, 16),
            tier("Talc", '🧼', 194, 16),
            tier("Gypsum", '🪟', 255, 16),
            tier("Calcite", '🟧', 94, 231),
            tier("Fluorite", '🟪', 151, 16),
            tier("Apatite", '🦷', 30, 231),
            tier("Feldspar", '🧱', 217, 16),
            tier("Quartz", '🔮', 153, 16),
            tier("Topaz", '🟡', 130, 231),
            tier("Corundum", '🔴', 24, 231),
            tier("Moissanite", '🌠', 53, 231),
            tier("Diamond", '💎', 231, 16),
        ],
        facts: &[
            "Mohs 1 to 2. It's the 'lead' in pencils, and unlike most minerals it conducts electricity.",
            "Mohs 1, the softest mineral. A fingernail scratches it, and it's ground into baby powder.",
            "Mohs 2, so a fingernail scratches it. Heated, it makes plaster of Paris and drywall.",
            "Mohs 3. It fizzes in weak acid, and it makes up limestone and marble.",
            "Mohs 4. It often glows under ultraviolet light, and fluorescence was named after it.",
            "Mohs 5. A form of it makes up tooth enamel, and it's mined for phosphate fertilizer.",
            "Mohs 6. The most common mineral group in Earth's crust, it's used in glass and ceramics.",
            "Mohs 7. Its crystals vibrate at a steady rate under voltage, which keeps time in watches.",
            "Mohs 8. Pure stones are colorless, and nearly all blue ones sold are irradiated.",
            "Mohs 9. Red crystals of it are rubies, and other colors are sapphires.",
            "Mohs 9.5. Henri Moissan found it in 1893 in a meteor crater; nearly all sold is lab-made.",
            "Mohs 10, the hardest natural mineral, yet it's pure carbon, just like soft graphite.",
        ],
    },
    // The web version draws these tiers as sprites too. See web/src/sprites/.
    Theme {
        id: "fusion",
        name: "Fusion",
        win_message: "You forged Uranium!",
        extra_tier: Some(8),
        tiers: &[
            tier("Quark", '✨', 54, 231),
            tier("Proton", '🔴', 217, 16),
            tier("Hydrogen", '💧', 153, 16),
            tier("Helium", '🎈', 229, 16),
            tier("Carbon", '💎', 240, 231),
            tier("Oxygen", '💨', 39, 16),
            tier("Neon", '🏮', 202, 16),
            tier("Silicon", '💻', 60, 231),
            tier("Nickel", '🧲', 183, 16),
            tier("Iron", '🔩', 130, 231),
            tier("Gold", '🪙', 220, 16),
            tier("Uranium", '🟢', 22, 231),
        ],
        facts: &[
            "In the first few millionths of a second after the Big Bang, they roamed free in a plasma.",
            "Quarks joined in threes to make these about a millionth of a second after the Big Bang.",
            "Its atoms formed about 380,000 years after the Big Bang, when nuclei captured electrons.",
            "Most formed in the Big Bang's first few minutes, and stars like the Sun still make more.",
            "Aging stars make it by fusing three helium nuclei at once, in the triple-alpha process.",
            "Stars make it by adding a helium nucleus to carbon. It's the third most common element.",
            "Stars over about eight times the Sun's mass make it by fusing carbon late in their lives.",
            "Massive stars make it by fusing oxygen, then fuse it into iron in about their last day.",
            "Silicon burning makes it as an unstable isotope, which decays through cobalt into iron.",
            "Fusing it yields no energy, so a massive star's core collapses once it fills with it.",
            "Much of it likely forms when neutron stars collide, as a merger seen in 2017 showed.",
            "Neutron star mergers or rare supernovae make it by rapid neutron capture.",
        ],
    },
    // The web version draws these tiers as sprites too. See web/src/sprites/.
    Theme {
        id: "computing",
        name: "Computing",
        win_message: "You built the Internet!",
        extra_tier: Some(2),
        tiers: &[
            tier("Transistor", '🔌', 28, 231),
            tier("Logic gate", '🚪', 71, 16),
            tier("Flip-flop", '🩴', 65, 231),
            tier("Adder", '🧮', 37, 16),
            tier("ALU", '🔣', 30, 231),
            tier("CPU", '🧠', 24, 231),
            tier("Opcode", '🔢', 17, 231),
            tier("Assembly", '📝', 60, 231),
            tier("Compiler", '🏭', 130, 231),
            tier("OS", '💻', 33, 16),
            tier("App", '📱', 177, 16),
            tier("Internet", '🌐', 214, 16),
        ],
        facts: &[
            "A switch with no moving parts, made at Bell Labs in 1947. Chips now hold billions.",
            "Turns on/off inputs into an output. NAND alone can build every other gate.",
            "Holds one bit. Eccles and Jordan patented the first in 1918, built from vacuum tubes.",
            "A few gates add two binary digits, carrying a 1 just like long addition.",
            "Arithmetic logic unit: adds, compares, does logic. Von Neumann proposed it in 1945.",
            "Runs program instructions. Intel's 4004 (1971) was the first commercial microprocessor.",
            "Picks an instruction, like add or jump, in machine code: the only language chips run.",
            "Names like ADD and JMP for opcodes. Kathleen Booth is credited with inventing it in 1947.",
            "Turns code people write into machine code. Grace Hopper wrote an early one, A-0, in 1952.",
            "Shares the CPU, memory and files among programs. Unix began at Bell Labs in 1969.",
            "VisiCalc (1979), the first PC spreadsheet, made people buy Apple IIs just to run it.",
            "Links networks worldwide. ARPANET switched to the TCP/IP protocols on 1 January 1983.",
        ],
    },
    // The history of communication, in the order each way first appeared. The
    // web version draws these tiers as sprites too. See web/src/sprites/.
    Theme {
        id: "messages",
        name: "Messages",
        win_message: "You built a Smartphone!",
        extra_tier: Some(10),
        tiers: &[
            tier("Cave art", '🦬', 94, 231),
            tier("Cuneiform", '🧱', 109, 16),
            tier("Alphabet", '🔤', 179, 16),
            tier("Paper", '📜', 131, 231),
            tier("Printing", '📰', 189, 16),
            tier("Telegraph", '📨', 29, 231),
            tier("Telephone", '📞', 223, 16),
            tier("Radio", '📻', 152, 16),
            tier("Television", '📺', 61, 231),
            tier("Satellite", '📡', 217, 16),
            tier("Email", '📧', 24, 231),
            tier("Smartphone", '📱', 220, 16),
        ],
        facts: &[
            "Muna, Indonesia: a hand stencil at least 67,800 years old, the oldest dated so far",
            "Sumer, about 3200 BCE: reed wedges pressed into wet clay, at first to keep accounts",
            "Phoenicia, about 1000 BCE: 22 letters for sounds, ancestor of the Greek and Latin ones",
            "China, 105 CE: Cai Lun made sheets from bark, hemp, rags and fishnets; older scraps exist",
            "Mainz, about 1440: Gutenberg's press and metal type made books cheaper and spread ideas",
            "1844: Samuel Morse sent \"What hath God wrought\" from Washington to Baltimore",
            "1876: Alexander Graham Bell patented it, and days later said \"Mr. Watson, come here\"",
            "1901: Marconi reported hearing Morse \"S\" sent across the Atlantic to Newfoundland",
            "London, 1926: John Logie Baird showed moving faces to Royal Institution members",
            "1962: Telstar 1 relayed the first live TV pictures across the Atlantic",
            "1971: Ray Tomlinson sent mail between networked computers, choosing @ for user@host",
            "IBM's Simon came first, in 1994; Apple's iPhone in 2007 made touchscreen phones the norm",
        ],
    },
    // The web version draws these tiers as sprites too. See web/src/sprites/.
    // Tiers follow the order the groups first appear in the fossil record. Mosses
    // come late because their oldest certain fossils are only about 330 million
    // years old, though their lineage is much older.
    Theme {
        id: "botany",
        name: "Botany",
        win_message: "You grew a Flower!",
        extra_tier: Some(6),
        tiers: &[
            tier("Algae", '🌊', 31, 231),
            tier("Liverwort", '🍀', 180, 16),
            tier("Clubmoss", '🪴', 229, 16),
            tier("Fern", '🌿', 189, 16),
            tier("Horsetail", '🎋', 223, 16),
            tier("Seed fern", '🌰', 66, 231),
            tier("Scale tree", '🪵', 194, 16),
            tier("Moss", '🌱', 145, 16),
            tier("Conifer", '🌲', 153, 16),
            tier("Cycad", '🌴', 222, 16),
            tier("Ginkgo", '🍂', 60, 231),
            tier("Flower", '🌸', 24, 231),
        ],
        facts: &[
            "Green seaweeds left fossils about a billion years ago. Land plants evolved from their kin.",
            "Spores like its own, about 470 million years old, are the oldest known land plant fossils.",
            "Among the first plants with veins to carry water, over 420 million years ago.",
            "Around for at least 380 million years. Its new leaves unroll from coiled fiddleheads.",
            "Known since the Late Devonian. Its stems are gritty with silica, once used to scrub pots.",
            "Bore the first seeds, over 360 million years ago, letting plants spread away from water.",
            "Kin of clubmosses up to 40 m tall. Its Carboniferous swamp forests left much of our coal.",
            "An old line, but fragile: its first sure fossils are only about 330 million years old.",
            "Appeared about 310 million years ago. Its seeds sit bare on cone scales, not in a fruit.",
            "Known from about 280 million years ago. Its sperm cells swim to the egg, like a fern's.",
            "Only one species is left, its fan leaves much like those in Jurassic fossils.",
            "Pollen first appears about 135 million years ago. Now about 9 in 10 plant species flower.",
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
    // already stands for the equids. The web version draws these tiers as
    // sprites too. See web/src/sprites/.
    Theme {
        id: "domestication",
        name: "Tamed",
        win_message: "You bred a Goldfish!",
        extra_tier: Some(5),
        tiers: &[
            tier("Dog", '🐕', 60, 231),
            tier("Sheep", '🐑', 107, 16),
            tier("Cattle", '🐄', 186, 16),
            tier("Pig", '🐖', 65, 231),
            tier("Cat", '🐈', 146, 16),
            tier("Donkey", '🫏', 223, 16),
            tier("Llama", '🦙', 67, 16),
            tier("Silkworm", '🐛', 182, 16),
            tier("Horse", '🐎', 193, 16),
            tier("Chicken", '🐓', 117, 16),
            tier("Dromedary", '🐪', 131, 231),
            tier("Goldfish", '🐠', 24, 231),
        ],
        facts: facts::domestication::FACTS,
    },
    // Chinese dynasties in order, skipping the periods of division between
    // them. Xia, which archaeology hasn't confirmed, is the extra tier, so only
    // 12-tier boards show it. The web version draws these tiers as sprites too.
    // See web/src/sprites/.
    Theme {
        id: "dynasties",
        name: "Dynasties",
        win_message: "You reached the Qing!",
        extra_tier: Some(0),
        tiers: &[
            tier("Xia", '🌊', 222, 16),
            tier("Shang", '🐢', 60, 231),
            tier("Zhou", '🔔', 223, 16),
            tier("Qin", '🧱', 109, 16),
            tier("Han", '🐫', 31, 231),
            tier("Jin", '📜', 95, 231),
            tier("Sui", '🛶', 152, 16),
            tier("Tang", '🐎', 23, 231),
            tier("Song", '🧭', 65, 231),
            tier("Yuan", '🏹', 143, 16),
            tier("Ming", '🏺', 174, 16),
            tier("Qing", '🐉', 220, 16),
        ],
        facts: &[
            "c. 2070–1600 BCE in tradition, begun by Yu the Great, who tamed floods. Still unproven.",
            "c. 1600–1046 BCE, the first proven dynasty. Its oracle bones hold China's oldest writing.",
            "1046–256 BCE, the longest dynasty. It claimed the Mandate of Heaven. Confucius lived then.",
            "221–206 BCE. The first unified empire, with one script, one coinage, one set of weights.",
            "206 BCE–220 CE. Opened the Silk Road and invented paper. The Three Kingdoms followed.",
            "266–420. Wang Xizhi, the Sage of Calligraphy, wrote the Orchid Pavilion Preface in 353.",
            "581–618. Ended the Northern and Southern dynasties' split and built the Grand Canal.",
            "618–907. A golden age of Li Bai's and Du Fu's poems, and of the oldest dated printed book.",
            "960–1279. After the Five Dynasties came movable type, the sea compass and paper money.",
            "1271–1368. The Mongol dynasty of Kublai Khan, who made Dadu, now Beijing, his capital.",
            "1368–1644. Zheng He's fleets sailed to East Africa, and the Forbidden City was built.",
            "1644–1912. The Manchus' last dynasty, which ended when the child emperor Puyi abdicated.",
        ],
    },
    // Consonants by place of articulation, from the lips to the throat. Names
    // stay short enough for a terminal tile, so labiodental is "Lip-teeth" and
    // postalveolar is "Post-ridge", the ridge being the alveolar ridge. The web
    // version draws these tiers as sprites. See web/src/sprites/.
    // Epiglottal is the extra tier, so only 12-tier boards show it: it's the
    // rarest place here, and some phoneticians (Esling) count it as part of
    // the pharyngeal place, telling the two apart by manner instead.
    Theme {
        id: "phonemes",
        name: "Phonemes",
        win_message: "You reached the glottis!",
        extra_tier: Some(10),
        tiers: &[
            tier("Bilabial", '👄', 217, 16),
            tier("Lip-teeth", '🫦', 210, 16),
            tier("Dental", '🦷', 223, 16),
            tier("Alveolar", '👅', 222, 16),
            tier("Post-ridge", '🤫', 193, 16),
            tier("Retroflex", '🌀', 151, 16),
            tier("Palatal", '🦴', 116, 16),
            tier("Velar", '👃', 110, 16),
            tier("Uvular", '🍇', 67, 16),
            tier("Pharyngeal", '🧣', 61, 231),
            tier("Epiglottal", '🚪', 96, 231),
            tier("Glottal", '🎤', 53, 231),
        ],
        facts: &[
            "Made by closing both lips. Most languages have /p/, but Standard Arabic lacks it.",
            "Lower lip on upper teeth. A 2019 study argued it spread as farming softened food.",
            "The th of English thin, also heard in Greek, Castilian Spanish and Arabic.",
            "Tongue tip on the gum ridge. English t is made there, French and Spanish t on the teeth.",
            "The sh of English ship. Its symbol, esh, grew out of the old long s, ſ.",
            "Tongue tip curled back toward the roof of the mouth. Common in India, as in Hindi.",
            "The y of English yes. Its IPA letter comes from German and others that spell it j.",
            "Back of the tongue on the soft palate. About 9 in 10 languages have /k/.",
            "Tongue back meets the uvula, Latin for little grape. Arabic qaf, as in Qatar, says it.",
            "Tongue root squeezes the throat. It's the Arabic ḥa in Muhammad.",
            "A rasp low in the throat, often trilled. Agul, spoken in Dagestan, uses it.",
            "The catch in uh-oh: the vocal folds shut off the air, then let it go.",
        ],
    },
    // Databases in the order they appeared, from the punched cards of the
    // 1890 US census through the first database systems (GE's IDS in use by
    // 1964, then IBM's IMS in 1968) and SQL's start in System R, to Google's
    // Spanner. The web version draws each tier as a pixel-art sprite of its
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
            tier("Punch card", '🎫', 223, 16),
            tier("IDS", '🔗', 180, 16),
            tier("IMS", '🚀', 67, 16),
            tier("System R", '🔬', 25, 231),
            tier("Oracle", '🔮', 160, 231),
            tier("dBase", '💾', 109, 16),
            tier("Postgres", '🐘', 24, 231),
            tier("MySQL", '🐬', 173, 16),
            tier("SQLite", '📱', 117, 16),
            tier("Bigtable", '🌍', 71, 16),
            tier("MongoDB", '🍃', 22, 231),
            tier("Spanner", '🌐', 220, 16),
        ],
        facts: &[
            "Pins through holes tallied the 1890 US census in six months. The 1880 one took 8 years.",
            "Charles Bachman's GE system, in use by 1964, is called the first DBMS. Turing Award 1973.",
            "IBM and North American Aviation built it to track Apollo parts. First said READY in 1968.",
            "IBM's 1970s prototype of Codd's relational model. Its language, SEQUEL, was renamed SQL.",
            "The first SQL database for sale, June 1979. Its first release was called Version 2.",
            "Began as Vulcan, written at JPL in 1978 to win a football pool. Launched as II, never I.",
            "Michael Stonebraker began it at Berkeley in 1986. It learned SQL in 1994.",
            "Named after co-founder Monty Widenius's daughter, My. Its dolphin is called Sakila.",
            "In every phone and browser. Probably used more than all other databases combined.",
            "Google's 2006 design for petabytes on thousands of servers. Google Earth kept data in it.",
            "Short for \"humongous\". Built by ex-DoubleClick engineers and launched in 2009.",
            "Google's planet-wide database. GPS receivers and atomic clocks keep its time.",
        ],
    },
    // Indo-European languages, one per branch, from the most recently written
    // down to the earliest attested, with reconstructed Proto-Indo-European on
    // top. Each is dated by its earliest written evidence, its own or inside
    // another language's text: Indo-Aryan by the gods' names in a Mitanni
    // treaty, since the Rigveda was handed down orally, Greek by Linear B, and
    // Hittite by names in Old Assyrian tablets from Kanesh. Irish counts from
    // Primitive Irish in Ogham. The web version draws these tiers as sprites
    // of the objects that hold that evidence. See web/src/sprites/.
    // Lithuanian, whose first text is the youngest, is the extra tier, so only
    // 12-tier boards show it.
    Theme {
        id: "indo-european",
        name: "Indo-Euro",
        win_message: "You reconstructed PIE!",
        extra_tier: Some(0),
        tiers: &[
            tier("Lithuanian", '📖', 230, 16),
            tier("Albanian", '🦅', 224, 16),
            tier("Slavonic", '🔤', 223, 16),
            tier("Tocharian", '🐫', 222, 16),
            tier("Armenian", '🍇', 186, 16),
            tier("Irish", '🪨', 151, 16),
            tier("Gothic", '🪶', 152, 16),
            tier("Latin", '🐺', 174, 16),
            tier("Indo-Aryan", '🐎', 137, 16),
            tier("Greek", '🏺', 166, 16),
            tier("Hittite", '🧱', 94, 231),
            tier("PIE", '🐑', 214, 16),
        ],
        facts: &[
            "Its oldest text, prayers handwritten into a book printed in 1503, was found only in 1962.",
            "Its oldest known text is a baptism formula, recorded at a church synod in Mat in 1462.",
            "The brothers Cyril and Methodius devised its first alphabet, Glagolitic, in the 800s.",
            "Known from Silk Road manuscripts in western China, mostly Buddhist texts of the 500s–700s.",
            "The priest Mesrop Mashtots devised its alphabet in 406 or 407, presumably for the Bible.",
            "First written in Ogham, strokes and notches cut along a stone's edge, from about the 300s.",
            "Bishop Wulfila put the Bible into it in the mid-300s. Only runes are older in Germanic.",
            "An inscription of about 560 BCE under the Lapis Niger in Rome's Forum is among its oldest.",
            "Mitanni's king swore by its gods Mitra, Varuna and Indra in a treaty of about 1350 BCE.",
            "Written in Linear B from about 1400 BCE, on clay tablets that are mostly palace records.",
            "The oldest recorded Indo-European language. Bedřich Hrozný proved its kinship in 1915.",
            "No text survives. In 1868 August Schleicher wrote a fable in it about a sheep and horses.",
        ],
    },
    // Theories of language in the order they were put forward, each dated by
    // its founding work or event, so the order is strictly chronological. The
    // relativity tier is Sapir's, dated by his 1929 essay: Whorf's essays came
    // after Bloomfield's Language (1933). The web version draws each tier as a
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
            tier("Panini", '🪷', 222, 16),
            tier("Alexandria", '📜', 223, 16),
            tier("Comparison", '🌳', 151, 16),
            tier("Grimm", '🐺', 181, 16),
            tier("Neogrammar", '📏', 180, 16),
            tier("Saussure", '📄', 188, 16),
            tier("Prague", '🏰', 174, 16),
            tier("Sapir", '👓', 110, 16),
            tier("Bloomfield", '🔬', 23, 231),
            tier("Generative", '🧠', 61, 231),
            tier("Labov", '🏬', 96, 231),
            tier("Optimality", '👉', 220, 16),
        ],
        facts: &[
            "c. 500 BCE. About 4,000 brief rules in eight chapters describe the Sanskrit of his day.",
            "c. 150 BCE. Aristarchus marked doubtful Homer lines; harsh critics are still \"aristarchs.\"",
            "1786. Jones found Sanskrit, Greek and Latin \"sprung from some common source.\"",
            "1822. Germanic p, t, k became f, th, h: Latin pater, tres, cornu, but father, three, horn.",
            "1878. Osthoff and Brugmann, in Leipzig: sound laws apply to every word, without exception.",
            "1916. Notes on his Geneva lectures, published after his death, split langue from parole.",
            "1926. Mathesius's circle. In 1931 it called a phoneme a sound unit that can't be split.",
            "1929. The \"real world\" is \"unconsciously built up on the language habits of the group.\"",
            "1933. His book Language called stating meanings \"the weak point in language-study.\"",
            "1957. Chomsky: \"Colorless green ideas sleep furiously\" is grammatical but means nothing.",
            "1966. Asked for the \"fourth floor,\" 62% of Saks staff said an r, and 20% at S. Klein.",
            "1993. Prince and Smolensky: the output is the candidate that best fits ranked constraints.",
        ],
    },
    // Grammatical features of the world's languages, from the most common to
    // the rarest, by the share of languages with each in the World Atlas of
    // Language Structures (WALS, wals.info). Each tier is one WALS value, or a
    // sum of values, such as every position of a question particle. Chapters
    // sample different languages, so tiers compare shares, not counts. The
    // climb ends on the three rarest word orders, and OSV, the dominant order
    // in only 4 of 1,376 languages, is the top. With 11 tiers, it fits only
    // the 4x4 board. The web version draws these tiers as sprites, small
    // diagrams of word blocks. See web/src/sprites/syntax.rs.
    Theme {
        id: "syntax",
        name: "Syntax",
        win_message: "You found OSV!",
        extra_tier: None,
        tiers: &[
            tier("SubjAffix", '🧩', 230, 16),
            tier("QParticle", '💬', 229, 16),
            tier("Evidential", '👀', 222, 16),
            tier("SOV", '🗾', 216, 16),
            tier("Clusivity", '🫂', 174, 16),
            tier("Ergative", '🧊', 152, 16),
            tier("NoProDrop", '👤', 110, 16),
            tier("NounClass", '🦁', 67, 16),
            tier("VOS", '🌴', 23, 231),
            tier("OVS", '🐆', 61, 231),
            tier("OSV", '💎', 54, 231),
        ],
        facts: &[
            "Spanish 'hablo' means 'I speak': the ending names the subject, so 'yo' is optional.",
            "Japanese turns a statement into a yes/no question by adding 'ka' at the very end.",
            "Turkish 'Ahmet geldi' is 'Ahmet came' as seen; 'Ahmet gelmiş' is 'Ahmet came', unseen.",
            "The commonest word order: Japanese 'John ga tegami o yonda' is 'John letter read'.",
            "Tagalog has two words for 'we': tayo includes the listener, kami leaves them out.",
            "West Greenlandic marks the subject of 'see' with a case the subject of 'sleep' lacks.",
            "English needs the 'I' in 'I was singing'; this type clusters in N. Europe and W. Africa.",
            "Swahili sorts nouns by prefix: m-tu 'person', wa-tu 'people', ki-tabu 'book'.",
            "Malagasy puts the subject last. WALS finds none on the mainland of Africa or Eurasia.",
            "Hixkaryana 'toto yahosɨye kamara', 'man grabbed jaguar', means the jaguar grabbed the man.",
            "Only 4 WALS languages use it, such as Nadëb of Brazil and Warao of Venezuela.",
        ],
    },
    // Philosophers of the 19th and 20th centuries, from Hegel to Sartre, the
    // line-up of a standard survey course, in order of birth. Wittgenstein
    // and Heidegger were both born in 1889, Wittgenstein first, in April.
    // Three names are too long for the terminal's tiles, so the tiles shorten
    // them where the word divides, and the panel and the web show them whole.
    // The web version draws these tiers as pixel-art portraits. See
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
            tier("Hegel", '🦉', 230, 16),
            abbreviated_tier("Schopen.", "Schopenhauer", '🐩', 223, 16),
            tier("Mill", '🗽', 194, 16),
            abbreviated_tier("Kierke.", "Kierkegaard", '🎭', 217, 16),
            tier("Marx", '🏭', 167, 16),
            tier("Nietzsche", '🔨', 179, 16),
            tier("Frege", '⭐', 152, 16),
            tier("Husserl", '🔍', 146, 16),
            tier("Russell", '💈', 67, 16),
            abbreviated_tier("Wittgen.", "Wittgenstein", '🪜', 60, 231),
            tier("Heidegger", '🌲', 22, 231),
            tier("Sartre", '🚪', 53, 231),
        ],
        facts: &[
            "Was finishing The Phenomenology of Spirit in late 1806 as Napoleon's troops occupied Jena.",
            "In 1820 he timed his Berlin lectures to clash with Hegel's. Few students came to his.",
            "Began Greek at three and Latin at eight. As an MP from 1865, he urged votes for women.",
            "Broke off his engagement in 1841, then wrote as Johannes Climacus and other pseudonyms.",
            "Wrote much of Capital (1867) in the British Museum's Round Reading Room in London.",
            "Made a professor of classical philology at Basel in 1869, aged 24, the youngest ever.",
            "Russell's 1902 letter found a contradiction in his Basic Laws as volume 2 was in proof.",
            "Did a doctorate in mathematics. In 1938 his manuscripts were smuggled out of Nazi Germany.",
            "Jailed for anti-war writing in 1918, and at 89 for an anti-nuclear protest. Nobel in 1950.",
            "The Tractatus (1921) says its reader must throw away its ladder after climbing up it.",
            "Being and Time (1927) stayed unfinished. Only about a third of the planned book appeared.",
            "Declined the 1964 Nobel in Literature, saying a writer shouldn't become an institution.",
        ],
    },
    // Greek philosophers, from Thales to Epicurus, the line-up of a standard
    // ancient philosophy survey, in order of birth. Dates before Socrates are
    // ancient estimates. Zeno and Empedocles were born about the same time,
    // and Zeno comes first because Apollodorus put his prime twenty years
    // earlier. Democritus, though counted among the pre-Socratics, was born
    // after Socrates. The web version draws these tiers as pixel-art
    // portraits. See web/src/sprites/greek.rs.
    // Empedocles is the extra tier, so only 12-tier boards show him: the
    // course carries Democritus's answer to Parmenides on to Epicurus.
    Theme {
        id: "greek",
        name: "Greeks",
        win_message: "You reached Epicurus!",
        extra_tier: Some(6),
        tiers: &[
            tier("Thales", '💧', 195, 16),
            abbreviated_tier("Anaximan.", "Anaximander", '🐟', 223, 16),
            tier("Pythagoras", '📐', 187, 16),
            tier("Heraclitus", '🔥', 209, 16),
            tier("Parmenides", '🌙', 189, 16),
            tier("Zeno", '🐢', 151, 16),
            tier("Empedocles", '🌋', 166, 16),
            tier("Socrates", '🪰', 137, 16),
            tier("Democritus", '😄', 110, 16),
            tier("Plato", '🏫', 67, 16),
            tier("Aristotle", '🐙', 24, 231),
            tier("Epicurus", '🏡', 22, 231),
        ],
        facts: &[
            "Herodotus says he foretold an eclipse that halted a battle. It came on 28 May 585 BC.",
            "Drew the first map of the world, and said the first humans were born from fish.",
            "Wrote nothing. Xenophanes mocked him for hearing a dead friend's soul in a beaten puppy.",
            "Called the world order an ever-living fire, kindling and quenched in measures.",
            "Wrote in epic hexameter verse, and saw that the moon shines by light from the sun.",
            "Argued that a runner can never overtake a slower one, nor can a flying arrow move.",
            "Called fire, air, earth and water the four roots of all, joined by Love, split by Strife.",
            "Wrote nothing. Sentenced to death in 399 BC for impiety and corrupting the young.",
            "Wrote that sweet and bitter, hot and cold exist by convention: in reality, atoms and void.",
            "Founded the Academy in Athens after a trip to Sicily, his base for the rest of his life.",
            "Joined Plato's Academy at about 17 and stayed 20 years. Tutored Alexander from 343 BC.",
            "Taught in a garden he bought in Athens, and held that death is nothing to us.",
        ],
    },
    // Milestones of the French Revolution in order, from the Estates-General of
    // May 1789 to Bonaparte's coup of 18 Brumaire, November 1799, where most
    // histories end it. The web version draws each tier as a pixel-art sprite
    // of an emblem of its event. See web/src/sprites/. The Women's March on
    // Versailles is the extra tier, so only 12-tier boards show it: of the
    // twelve, it's the one a short course most often folds into another.
    Theme {
        id: "revolution",
        name: "1789",
        win_message: "You reached 18 Brumaire!",
        extra_tier: Some(4),
        tiers: &[
            tier("Estates", '🪶', 230, 16),
            abbreviated_tier("Tennis.", "Tennis Oath", '🎾', 187, 16),
            tier("Bastille", '🏰', 248, 16),
            abbreviated_tier("Rights.", "Rights of Man", '📜', 223, 16),
            abbreviated_tier("Women's M.", "Women's March", '🥖', 180, 16),
            tier("Varennes", '🐎', 137, 16),
            tier("Republic", '🐓', 75, 16),
            tier("Regicide", '👑', 220, 16),
            tier("Terror", '🔪', 160, 231),
            tier("Thermidor", '🦞', 209, 16),
            tier("Directory", '🎩', 54, 231),
            tier("Brumaire", '🌁', 19, 231),
        ],
        facts: &[
            "Met in May 1789 for the first time since 1614, with about 1,200 deputies at Versailles.",
            "Locked out of their hall, deputies swore never to part until France had a constitution.",
            "Stormed on 14 July 1789, it held just seven prisoners. Tearing it down took 18 months.",
            "Article 1, adopted 26 August 1789: \"Men are born and remain free and equal in rights.\"",
            "Marching for bread, they brought the king to Paris. He never lived at Versailles again.",
            "The king fled in June 1791. A postmaster recognized him and had his carriage stopped.",
            "Proclaimed at the autumn equinox, 22 September 1792. Its calendar counted years from then.",
            "Louis XVI was guillotined on 21 January 1793, a day after his sentence was announced.",
            "Made \"the order of the day\" in Sept. 1793. Over 16,000 were officially condemned to death.",
            "The president's bell drowned out Robespierre. Arrested, he was guillotined the next day.",
            "Five directors, each at least forty years old, shared power. One was replaced every year.",
            "Grenadiers cleared out the Five Hundred, and three consuls, Bonaparte one, took power.",
        ],
    },
    // Ciphers in the order they appear in the record, from the letter swaps
    // of the Hebrew Bible to the post-quantum standard NIST approved in 2024.
    // The web version draws each tier as a pixel-art sprite of its device or
    // a symbol of it. See web/src/sprites/.
    // The scytale is the extra tier, so only 12-tier boards show it: it's the
    // least certain, since some historians doubt it ever hid a message.
    Theme {
        id: "cryptography",
        name: "Ciphers",
        win_message: "You went post-quantum!",
        extra_tier: Some(1),
        tiers: &[
            tier("Atbash", '📜', 230, 16),
            tier("Scytale", '🪵', 223, 16),
            tier("Caesar", '🦅', 174, 16),
            tier("al-Kindi", '📊', 179, 16),
            tier("Alberti", '🧭', 108, 16),
            tier("Vigenère", '🔑', 109, 16),
            abbreviated_tier("One-time.", "One-time pad", '📓', 137, 16),
            tier("Enigma", '💡', 101, 16),
            tier("DES", '🧱', 66, 16),
            tier("RSA", '🔐', 24, 231),
            tier("AES", '🔒', 22, 231),
            tier("ML-KEM", '💠', 54, 231),
        ],
        facts: &[
            "Pairs the alphabet's first and last letters. Jeremiah writes Babel as Sheshach this way.",
            "Plutarch says Spartan orders went on a strip that only a matching staff made readable.",
            "Suetonius says the dictator's private letters put D for A, shifting each letter by three.",
            "His 9th-century treatise is the oldest known guide to cracking ciphers by letter counts.",
            "His 1467 two-ring disk let a message change alphabets as it went, a polyalphabetic first.",
            "Giovan Battista Bellaso published it in 1553. The 19th century credited the wrong man.",
            "Banker Frank Miller described it in 1882, 35 years before Vernam's teleprinter version.",
            "Patented in 1918. In late 1932 Poland's Marian Rejewski worked out its rotor wiring.",
            "Its 56-bit key fell in 56 hours in 1998 to a machine EFF built for under $250,000.",
            "GCHQ's Clifford Cocks found the same scheme in 1973. It stayed secret until 1997.",
            "Belgians Joan Daemen and Vincent Rijmen designed it. NIST picked it from 15 in 2000.",
            "First called CRYSTALS-Kyber. A NIST standard since 2024, made to resist quantum computers.",
        ],
    },
    // Empires from around the world, in order of their largest land area as
    // Rein Taagepera estimated it (1978, 1979 and 1997), the figures that
    // Turchin, Adams and Hall (2006) also use, from Akkad to the British
    // Empire. The estimates are measured on atlas maps, so close pairs such as
    // Rome (5.0 million km²) and the Achaemenids (5.5) could swap under other
    // estimates. Qing and Han are left out, since Dynasties has them.
    // The web version draws these tiers as sprites, each an object or building
    // the empire is known for. See web/src/sprites/.
    // Assyria is the extra tier, so only 12-tier boards show it: Akkad already
    // stands for Mesopotamia, and the boards without it keep every continent.
    Theme {
        id: "empires",
        name: "Empires",
        win_message: "You built the British Empire!",
        extra_tier: Some(2),
        tiers: &[
            tier("Akkadian", '👑', 223, 16),
            tier("Mali", '🪙', 220, 16),
            tier("Assyrian", '🦁', 187, 16),
            tier("Inca", '🦙', 173, 16),
            tier("Mughal", '🐘', 115, 16),
            tier("Roman", '🦅', 167, 16),
            tier("Achaemenid", '🐎', 74, 16),
            tier("Umayyad", '🕌', 22, 231),
            tier("Spanish", '🚢', 136, 16),
            tier("Russian", '🚂', 67, 16),
            tier("Mongol", '🏹', 94, 231),
            tier("British", '🌍', 54, 231),
        ],
        facts: &[
            "Founded by Sargon about 2340 BC, often called the first empire. Its capital is still lost.",
            "Mansa Musa spent so much gold in Cairo in 1324 that its value there fell, al-Umari wrote.",
            "Ashurbanipal's library at Nineveh left over 30,000 clay tablets and fragments.",
            "Its roads ran about 40,000 km through six of today's countries, with no wheeled transport.",
            "Shah Jahan built the Taj Mahal from 1632 to 1653 as a tomb for his wife, Mumtaz Mahal.",
            "Widest in AD 117 under Trajan, about 5 million km², from Britain to Mesopotamia.",
            "Herodotus's praise of its mounted couriers is carved on New York's Farley Post Office.",
            "Ruled from Damascus, it reached from Spain to the Indus, about 11 million km² by 720.",
            "Its Manila galleons crossed the Pacific from 1565 to 1815, taking American silver to Asia.",
            "Its Trans-Siberian Railway, begun in 1891, runs 9,289 km from Moscow to Vladivostok.",
            "Founded in 1206, it became the largest contiguous empire, about 24 million km² by 1270.",
            "By 1920 it covered 35.5 million km², nearly a quarter of the land on Earth.",
        ],
    },
    // A starship's crew, from the newest cadet to the captain, as generic
    // science-fiction roles rather than any one story's. Each fact is real
    // history: where the word came from, or someone who did the job. The web
    // version draws these tiers as sprites.
    Theme {
        id: "scifi",
        name: "Sci-Fi",
        win_message: "You made Captain!",
        extra_tier: Some(1),
        tiers: &[
            tier("Cadet", '🔰', 188, 16),
            tier("Mechanic", '🔧', 223, 16),
            tier("Medic", '🩺', 217, 16),
            tier("Marine", '🪖', 180, 16),
            tier("Pilot", '🚀', 110, 16),
            tier("Scientist", '🧪', 140, 16),
            tier("Engineer", '🔩', 60, 231),
            tier("Navigator", '🧭', 23, 231),
            tier("Robot", '🤖', 172, 16),
            tier("Android", '🦾', 18, 231),
            tier("Commander", '🏅', 124, 231),
            tier("Captain", '🌟', 220, 16),
        ],
        facts: &[
            "In old France, younger sons of nobles joined the army unpaid to earn an officer's rank.",
            "Charlie Taylor built the Wright brothers' 12-horsepower engine for 1903 in six weeks.",
            "Unarmed, Desmond Doss saved 75 men on Okinawa in 1945 and won the Medal of Honor.",
            "England raised its first corps in 1664: 1,200 soldiers known as the Admiral's Regiment.",
            "Old English called a ship's guide a ládman, 'the man who leads the way'.",
            "William Whewell coined the word in an unsigned 1834 review, along with 'physicist'.",
            "For centuries the title went only to men who built engines of war for armies.",
            "In 1976, Mau Piailug guided a canoe from Hawaii to Tahiti with no instruments at all.",
            "Karel Čapek's 1920 play R.U.R. introduced the word, from Czech robota, 'drudgery'.",
            "By 1657, English used it for a man of flesh and bone that Albertus Magnus supposedly made.",
            "Created in 1674, the Royal Navy rank had 'master and' in front of its name until 1794.",
            "From Latin caput, 'head', like 'cadet', from a Late Latin word for 'little head'.",
        ],
    },
    // Chinese philosophers, from Laozi to Wang Yangming, the line-up of a
    // standard Chinese philosophy survey, in order of birth. Laozi's dates are
    // the Shiji's tradition, which makes him an older contemporary of
    // Confucius, and some scholars doubt he lived at all. Early dates are
    // estimates. The web version draws these tiers as pixel-art portraits. See
    // web/src/sprites/chinese.rs.
    // Yang Zhu is the extra tier, so only 12-tier boards show him: no book of
    // his survives, and he's known mostly through Mencius's attacks on him.
    Theme {
        id: "chinese",
        name: "Sages",
        win_message: "You reached Wang Yangming!",
        extra_tier: Some(3),
        tiers: &[
            tier("Laozi", '🐂', 230, 16),
            tier("Confucius", '🎵', 223, 16),
            tier("Mozi", '🏯', 187, 16),
            tier("Yang Zhu", '👤', 158, 16),
            tier("Mencius", '🌱', 150, 16),
            tier("Zhuangzi", '🦋', 153, 16),
            tier("Xunzi", '🪵', 180, 16),
            tier("Han Feizi", '🐇', 209, 16),
            abbreviated_tier("Dong Zh.", "Dong Zhongshu", '🌗', 72, 16),
            tier("Wang Bi", '🌑', 103, 16),
            tier("Zhu Xi", '📖', 124, 231),
            abbreviated_tier("Wang Yang.", "Wang Yangming", '🎍', 17, 231),
        ],
        facts: &[
            "Said to have left 5,000 characters with a border official, then vanished. May be a legend.",
            "Held office in his home state of Lu, then wandered the states seeking a ruler to serve.",
            "Taught care for all alike. His school condemned wars of aggression and defended cities.",
            "Wouldn't pluck one hair to benefit the world, Mencius says. No book of his survives.",
            "Held human nature good: anyone who sees a child about to fall into a well feels alarm.",
            "Dreamed he was a butterfly, then woke unsure if a butterfly was dreaming it was him.",
            "Held that human nature is bad, and goodness is artifice. Taught Han Fei and Li Si.",
            "A prince of Han who died in Qin custody in 233 BC, allegedly through his rival Li Si.",
            "Read disasters and strange omens as Heaven's warnings to a ruler who governs badly.",
            "Wrote commentaries on the Daodejing and Yijing that became standard. Died young, in 249.",
            "Grouped the Four Books. The Yuan later made his edition the basis of the civil exams.",
            "Stared at bamboo for days to grasp its principle and fell ill. Knowing and acting are one.",
        ],
    },
    // Indian philosophers, from Yajnavalkya to Ramanuja, the line-up of a
    // standard Indian philosophy survey across the schools: Vedanta, Samkhya,
    // Jain, Carvaka, Buddhist, Vaisheshika, Nyaya and Yoga. Most dates are
    // uncertain by centuries, so the order follows the usual estimates:
    // Kapila is known only from legend, Ajita was an elder of the Buddha's,
    // Kanada's sutra is put about 100 BC, and Gautama's and Patanjali's in the
    // first centuries AD, before Nagarjuna. The web version draws these tiers
    // as sprites in each tradition's iconography. See web/src/sprites/.
    // Patanjali is the extra tier, so only 12-tier boards
    // show him: Yoga shares Samkhya's metaphysics, which Kapila stands for.
    Theme {
        id: "indian",
        name: "Indian",
        win_message: "You reached Ramanuja!",
        extra_tier: Some(7),
        tiers: &[
            abbreviated_tier("Yajnaval.", "Yajnavalkya", '🐄', 230, 16),
            tier("Kapila", '🔢', 194, 16),
            tier("Mahavira", '🐜', 223, 16),
            tier("Ajita", '🧶', 187, 16),
            tier("Buddha", '🪷', 218, 16),
            tier("Kanada", '🌾', 221, 16),
            tier("Gautama", '🔍', 215, 16),
            tier("Patanjali", '🧘', 208, 16),
            tier("Nagarjuna", '🐍', 108, 16),
            tier("Vasubandhu", '💭', 166, 16),
            tier("Shankara", '🧭', 88, 231),
            tier("Ramanuja", '🙏', 54, 231),
        ],
        facts: &[
            "Claimed King Janaka's prize of 1,000 cows with gold on their horns, then won the debate.",
            "Known only from legend. His school, Samkhya, counts 25 realities, spirit and matter first.",
            "Made non-harming of all living beings the cardinal rule, and is said to have died fasting.",
            "Held that people are four elements, and that death annihilates fool and sage alike.",
            "Said to have lived to 80. Taught four truths: suffering, its origin, its end and the path.",
            "Sorted all that is into six categories, and held that matter is built of eternal atoms.",
            "Named four ways of knowing: perception, inference, analogy and testimony.",
            "Defined yoga as the stilling of the mind's fluctuations, in 195 terse sutras.",
            "Argued that nothing has an intrinsic nature of its own, so all things are empty.",
            "Tutored a Gupta crown prince, then took up Yogacara at his elder half-brother's urging.",
            "Hagiographies say he was born in Kerala, founded monasteries across India and died at 32.",
            "Tradition says he lived 120 years. Taught that souls and the world are the body of God.",
        ],
    },
    // The history of logic told through its systems, results and ideas rather
    // than its logicians, in historical order: from Aristotle's syllogism
    // through Stoic and medieval logic, Leibniz, Boole and Frege, to the crisis
    // in the foundations of mathematics and its answers in Gödel's
    // incompleteness and Turing's machine. Turing's machine settled Hilbert's
    // decision problem, the heir of Leibniz's dream of deciding any question by
    // calculation, so it closes the story. The web version draws these tiers
    // as pixel-art objects. See web/src/sprites/logic.rs. Modal logic is
    // the extra tier, so only 12-tier boards show it: it branches off the main
    // line from Aristotle to Turing.
    Theme {
        id: "logic",
        name: "Logic",
        win_message: "You built a Turing machine!",
        extra_tier: Some(9),
        tiers: &[
            tier("Syllogism", '📜', 230, 16),
            abbreviated_tier("Stoic.", "Stoic logic", '🔗', 223, 16),
            abbreviated_tier("Supposit.", "Supposition", '💬', 181, 16),
            tier("Calculemus", '🧮', 186, 16),
            tier("Boolean", '💡', 153, 16),
            tier("Quantifier", '🌐', 116, 16),
            abbreviated_tier("Peano ax.", "Peano axioms", '🪜', 150, 16),
            tier("Paradox", '💈', 209, 16),
            tier("Principia", '📚', 131, 231),
            tier("Modal", '🎲', 98, 231),
            tier("Incomplete", '🧩', 24, 231),
            tier("Computable", '💻', 22, 231),
        ],
        facts: &[
            "Aristotle's Prior Analytics, the earliest formal logic we have: two premises, one result.",
            "Chrysippus wrote over 300 books on logic. Its variables were numbers: if the 1st, the 2nd.",
            "Medieval theory of what words stand for. In \"man is a monosyllable\", man is just the word.",
            "In 1679 Leibniz gave concepts numbers: if animal is 2 and rational is 3, then man is 6.",
            "A self-taught schoolmaster's algebra of logic, 1847. By 1854, 1 was all and 0 was Nothing.",
            "Frege's 1879 Begriffsschrift wrote \"for every\" as a dip in a line. Few understood it.",
            "Set out in Latin in 1889, with ε, the first letter of Greek for \"is\", for set membership.",
            "Russell wrote to Frege on 16 June 1902, while Frege's second volume was in press.",
            "Its publisher expected to lose £600, so Whitehead and Russell paid £50 each to print it.",
            "C. I. Lewis built it from 1912 to fix \"implies\". In 1932 he and Langford set out S1 to S5.",
            "Gödel, 1931: any consistent system with enough arithmetic has claims it can't settle.",
            "Turing's 1936 machine reads a tape of squares. It proved no method can decide all logic.",
        ],
    },
    // Landmark works of fantasy, in the order they were published, from the
    // Old English Beowulf to Harry Potter. Each tier is a work, or a series
    // named for its first book, and its year is that of the edition its fact
    // is about: Beowulf's only manuscript, the Shidetang printing of Journey
    // to the West, and Galland's French Nights, the edition that brought them
    // to Europe. The web version draws each tier as a pixel-art sprite of a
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
            tier("Beowulf", '🐉', 230, 16),
            abbreviated_tier("Morte.", "Morte Darthur", '🏰', 222, 16),
            tier("Xiyouji", '🐒', 115, 16),
            tier("Les Contes", '🧚', 183, 16),
            tier("Nights", '🪔', 215, 16),
            tier("Grimm", '🐺', 150, 16),
            tier("Alice", '🐇', 217, 16),
            tier("Conan", '🪓', 173, 16),
            tier("The Hobbit", '💍', 65, 16),
            tier("Fellowship", '🌋', 88, 231),
            tier("Earthsea", '🌊', 24, 231),
            abbreviated_tier("Harry P.", "Harry Potter", '🪄', 53, 231),
        ],
        facts: &[
            "Survives in one manuscript, made about 1000 and scorched in a 1731 fire in London.",
            "William Caxton printed it in 1485. A manuscript turned up at Winchester College in 1934.",
            "A monk and the Monkey King go to India for sutras. Its 1592 edition survives in 4 copies.",
            "Madame d'Aulnoy's 1697 tales of the fairies are credited with giving the genre its name.",
            "Antoine Galland's French version added Aladdin, told to him in 1709 by Syrian Hanna Diyab.",
            "The first volume, in 1812, held 86 tales. The 1857 edition had 200, plus 10 legends.",
            "Recalled in 1865 because Tenniel disliked the printing. Only about 22 copies survive.",
            "Robert E. Howard's barbarian first appeared in the pulp Weird Tales in December 1932.",
            "Its reader's report came from the publisher's son Rayner Unwin, aged 10, paid a shilling.",
            "Part one of The Lord of the Rings, 1954. The book's length split it into three volumes.",
            "Ursula K. Le Guin deliberately gave its wizard hero, Ged, red-brown skin.",
            "Bloomsbury's first hardback printing, in 1997, was 500 copies, about 300 for libraries.",
        ],
    },
    // Philosophy written in Arabic in the Islamic world, from al-Kindi in
    // 9th-century Baghdad to Mulla Sadra in Safavid Shiraz, the line-up of a
    // standard course, in order of birth. Several were Persian, and
    // Maimonides was Jewish, but each wrote his major works in Arabic (the
    // Guide in Arabic set in Hebrew letters). Falsafa is Arabic for
    // philosophy. Two names are too long for the terminal's tiles, so the
    // tiles shorten them and the panel and the web show them whole. The web
    // version draws these tiers as pixel-art portraits. See
    // web/src/sprites/arabic.rs.
    // Al-Razi is the extra tier, so only 12-tier boards show him: most of his
    // philosophy is lost, and he stands outside the line from al-Kindi
    // through al-Farabi and Ibn Sina to Ibn Rushd that the course follows.
    Theme {
        id: "arabic",
        name: "Falsafa",
        win_message: "You reached Mulla Sadra!",
        extra_tier: Some(1),
        tiers: &[
            tier("al-Kindi", '🔦', 230, 16),
            tier("al-Razi", '🧪', 223, 16),
            tier("al-Farabi", '🎵', 187, 16),
            tier("Ibn Sina", '💊', 180, 16),
            tier("al-Ghazali", '🔥', 216, 16),
            tier("Ibn Tufayl", '🦌', 151, 16),
            tier("Ibn Rushd", '📜', 109, 16),
            tier("Maimonides", '🧭', 179, 16),
            tier("Suhrawardi", '🌅', 173, 16),
            tier("Ibn Arabi", '🕋', 30, 231),
            abbreviated_tier("Ibn Khald.", "Ibn Khaldun", '👑', 25, 231),
            abbreviated_tier("Mulla Sad.", "Mulla Sadra", '🌀', 54, 231),
        ],
        facts: &[
            "Later writers called him the philosopher of the Arabs. He wrote widely on optics, too.",
            "A Persian physician who held that five things are eternal: God, soul, matter, time, place.",
            "Called the second master, after Aristotle. He also wrote a Great Book of Music.",
            "Imagined a man made in mid-air, blind and touching nothing, who still knows he exists.",
            "Argued that God, not fire, makes cotton burn. Gave up his Baghdad post in 1095.",
            "Wrote a tale of a boy, nursed by a gazelle on an island, who reasons his way to God.",
            "Known in Latin Europe simply as the Commentator, for his commentaries on Aristotle.",
            "A Jewish thinker who wrote The Guide of the Perplexed in Arabic, completed in 1190.",
            "Called the Master of Illumination. Executed in Aleppo around 1191, accused of heresy.",
            "Born in Murcia, died in Damascus. Wrote that imagination is the widest known thing.",
            "Called group feeling a driving force of history. Born in Tunis, he met Timur.",
            "Held that existence, not essence, is what is real, and that substance itself moves.",
        ],
    },
    // Landmark works of science fiction in the order they were published,
    // from Lucian's voyage to the Moon to Liu Cixin's first contact, across
    // Greek, Latin, English, French, Russian, Polish and Chinese. The web
    // version draws each tier as a pixel-art sprite of a motif from its story.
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
            abbreviated_tier("True Hist.", "True History", '🌙', 230, 16),
            tier("Somnium", '🔭', 189, 16),
            abbreviated_tier("Blazing W.", "Blazing World", '🔥', 215, 16),
            abbreviated_tier("Frankenst.", "Frankenstein", '🧟', 108, 16),
            abbreviated_tier("20000 L.", "20000 Leagues", '🦑', 67, 16),
            abbreviated_tier("Time Mach.", "Time Machine", '🕐', 180, 16),
            tier("We", '🔢', 152, 16),
            tier("Foundation", '🌌', 61, 231),
            tier("Solaris", '🌊', 30, 231),
            tier("Dune", '🐛', 172, 16),
            abbreviated_tier("Neuroman.", "Neuromancer", '💾', 22, 231),
            tier("Three-Body", '🌞', 88, 231),
        ],
        facts: &[
            "Lucian swears it's all lies, his one true claim. A whirlwind carries his ship to the Moon.",
            "Drafted in 1609. A copy stolen in 1611 may have fed the witch trial of Kepler's mother.",
            "Margaret Cavendish's tale. In 1667 she became the first woman to visit the Royal Society.",
            "Came out anonymously on 1 January 1818. Mary Shelley was first named on the 1823 edition.",
            "Jules Verne's novel, serialized from 1869. Its electric submarine visits sunken Atlantis.",
            "Wells's first major fiction. Its traveller stops in AD 802,701, among Eloi and Morlocks.",
            "Written in 1920 and blocked in Soviet Russia, it first came out in English, in New York.",
            "Isaac Asimov's stories, from 1942, retold the fall of Rome as a galactic empire's.",
            "Stanisław Lem's novel reached English in 1970, translated from the French translation.",
            "Won the first Nebula for best novel, and shared the 1966 Hugo with a Roger Zelazny novel.",
            "William Gibson's first novel. It won the Hugo, the Nebula and the Philip K. Dick Award.",
            "Serialized in 2006. In 2015, the first translated novel to win the Hugo for best novel.",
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

/// The index of the mode with this id.
pub fn mode_index(id: &str) -> Option<usize> {
    MODES.iter().position(|mode| mode.id == id)
}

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

/// Points for creating a tile: 1, 2, 4, ... 1024.
pub fn tile_value(rank: u8) -> u32 {
    1 << (rank - 1)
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
                    result.gained += tile_value(rank + 1);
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

    /// Whether a theme, by its index, may be chosen now that the board is
    /// this one: it fits the board and it's unlocked in the theme tree. This
    /// is the one place that decides which themes a player can choose.
    pub fn theme_available(&self, index: usize, unlocks: &Unlocks) -> bool {
        self.theme_fits(index) && unlocks.theme_unlocked(self.themes[index].id)
    }

    /// Moves to the next available theme if switching is allowed. Returns true
    /// if it changed. The board and score are never touched.
    pub fn cycle_theme(&mut self, unlocks: &Unlocks) -> bool {
        if !self.can_switch_theme() {
            return false;
        }
        let count = self.themes.len();
        let next = (1..count)
            .map(|step| (self.theme + step) % count)
            .find(|&index| self.theme_available(index, unlocks));
        match next {
            Some(index) => {
                self.theme = index;
                true
            }
            None => false,
        }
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
            .map(tile_value)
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
            facts: &["a", "b", "c", "d", "e", "f", "g", "h", "i", "j", "k", "l"],
        },
        Theme {
            id: "eleven",
            name: "Eleven",
            win_message: "You made a K!",
            extra_tier: None,
            tiers: TWELVE_TIERS.split_at(11).0,
            facts: &["a", "b", "c", "d", "e", "f", "g", "h", "i", "j", "k"],
        },
        Theme {
            id: "other",
            name: "Other",
            win_message: "You made an L!",
            extra_tier: Some(3),
            tiers: &TWELVE_TIERS,
            facts: &["a", "b", "c", "d", "e", "f", "g", "h", "i", "j", "k", "l"],
        },
    ];

    static TWELVE_TIERS: [Tier; 12] = [
        tier("A", 'A', 1, 0),
        tier("B", 'B', 2, 0),
        tier("C", 'C', 3, 0),
        tier("D", 'D', 4, 0),
        tier("E", 'E', 5, 0),
        tier("F", 'F', 6, 0),
        tier("G", 'G', 7, 0),
        tier("H", 'H', 8, 0),
        tier("I", 'I', 9, 0),
        tier("J", 'J', 10, 0),
        tier("K", 'K', 11, 0),
        tier("L", 'L', 12, 0),
    ];

    const ELEVEN: usize = 1;

    #[test]
    fn every_theme_has_eleven_or_twelve_unique_tiers_that_fit() {
        assert_eq!(THEMES[0].id, "scale");
        assert_eq!(THEMES[1].id, "fantasy");
        assert_eq!(THEMES[2].id, "minerals");
        assert_eq!(THEMES[3].id, "fusion");
        assert_eq!(THEMES[4].id, "computing");
        assert_eq!(THEMES[5].id, "messages");
        assert_eq!(THEMES[6].id, "botany");
        assert_eq!(THEMES[7].id, "domestication");
        assert_eq!(THEMES[8].id, "dynasties");
        assert_eq!(THEMES[9].id, "phonemes");
        assert_eq!(THEMES[10].id, "databases");
        assert_eq!(THEMES[11].id, "indo-european");
        assert_eq!(THEMES[12].id, "theories");
        assert_eq!(THEMES[13].id, "syntax");
        assert_eq!(THEMES[14].id, "philosophers");
        assert_eq!(THEMES[15].id, "greek");
        assert_eq!(THEMES[16].id, "revolution");
        assert_eq!(THEMES[17].id, "cryptography");
        assert_eq!(THEMES[18].id, "empires");
        assert_eq!(THEMES[19].id, "scifi");
        assert_eq!(THEMES[20].id, "chinese");
        assert_eq!(THEMES[21].id, "indian");
        assert_eq!(THEMES[22].id, "logic");
        assert_eq!(THEMES[23].id, "fantasy-works");
        assert_eq!(THEMES[24].id, "arabic");
        assert_eq!(THEMES[25].id, "scifi-works");
        for theme in THEMES.iter().chain(&MIXED) {
            let count = theme.tiers.len();
            assert!(count == 11 || count == 12, "{}", theme.id);
            assert_eq!(theme.facts.len(), count, "{}", theme.id);
            // Only a 12-tier theme has a tier to skip.
            assert_eq!(theme.extra_tier.is_some(), count == 12, "{}", theme.id);
            let names: std::collections::HashSet<_> = theme.tiers.iter().map(|t| t.name).collect();
            let full_names: std::collections::HashSet<_> =
                theme.tiers.iter().map(|t| t.full_name).collect();
            let glyphs: std::collections::HashSet<_> =
                theme.tiers.iter().map(|t| t.glyph).collect();
            let backgrounds: std::collections::HashSet<_> =
                theme.tiers.iter().map(|t| t.bg).collect();
            assert_eq!(
                (
                    names.len(),
                    full_names.len(),
                    glyphs.len(),
                    backgrounds.len()
                ),
                (count, count, count, count)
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
                assert_ne!(tier.fg, tier.bg);
            }
            for fact in theme.facts {
                assert!(!fact.is_empty(), "{} has an empty fact", theme.id);
                assert!(fact.chars().count() <= MAX_FACT_CHARS, "{fact}");
                assert_eq!(fact.trim(), *fact, "{fact}");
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
        assert_eq!(THEMES[13].tiers.len(), 11); // Syntax
        let ids: std::collections::HashSet<_> = THEMES.iter().map(|t| t.id).collect();
        assert_eq!(ids.len(), THEMES.len());
        assert_eq!(THEMES[0].win_message, "You made a Universe!");
        assert_eq!(THEMES[1].win_message, "You trained a Wizard!");
        assert_eq!(THEMES[2].win_message, "You made a Diamond!");
        assert_eq!(THEMES[3].win_message, "You forged Uranium!");
        assert_eq!(THEMES[4].win_message, "You built the Internet!");
        assert_eq!(THEMES[5].win_message, "You built a Smartphone!");
        assert_eq!(THEMES[6].win_message, "You grew a Flower!");
        assert_eq!(THEMES[7].win_message, "You bred a Goldfish!");
        assert_eq!(THEMES[8].win_message, "You reached the Qing!");
        assert_eq!(THEMES[9].win_message, "You reached the glottis!");
        assert_eq!(THEMES[10].win_message, "You built Spanner!");
        assert_eq!(THEMES[11].win_message, "You reconstructed PIE!");
        assert_eq!(THEMES[12].win_message, "You reached Optimality!");
        assert_eq!(THEMES[13].win_message, "You found OSV!");
        assert_eq!(THEMES[14].win_message, "You reached Sartre!");
        assert_eq!(THEMES[15].win_message, "You reached Epicurus!");
        assert_eq!(THEMES[16].win_message, "You reached 18 Brumaire!");
        assert_eq!(THEMES[17].win_message, "You went post-quantum!");
        assert_eq!(THEMES[18].win_message, "You built the British Empire!");
        assert_eq!(THEMES[19].win_message, "You made Captain!");
        assert_eq!(THEMES[20].win_message, "You reached Wang Yangming!");
        assert_eq!(THEMES[21].win_message, "You reached Ramanuja!");
        assert_eq!(THEMES[22].win_message, "You built a Turing machine!");
        assert_eq!(THEMES[23].win_message, "You reached Hogwarts!");
        assert_eq!(THEMES[24].win_message, "You reached Mulla Sadra!");
        assert_eq!(THEMES[25].win_message, "You made first contact!");
        assert_eq!(theme_index("scale"), Some(0));
        assert_eq!(theme_index("fantasy"), Some(1));
        assert_eq!(theme_index("minerals"), Some(2));
        assert_eq!(theme_index("fusion"), Some(3));
        assert_eq!(theme_index("computing"), Some(4));
        assert_eq!(theme_index("messages"), Some(5));
        assert_eq!(theme_index("botany"), Some(6));
        assert_eq!(theme_index("domestication"), Some(7));
        assert_eq!(theme_index("dynasties"), Some(8));
        assert_eq!(theme_index("phonemes"), Some(9));
        assert_eq!(theme_index("databases"), Some(10));
        assert_eq!(theme_index("indo-european"), Some(11));
        assert_eq!(theme_index("theories"), Some(12));
        assert_eq!(theme_index("syntax"), Some(13));
        assert_eq!(theme_index("philosophers"), Some(14));
        assert_eq!(theme_index("greek"), Some(15));
        assert_eq!(theme_index("revolution"), Some(16));
        assert_eq!(theme_index("cryptography"), Some(17));
        assert_eq!(theme_index("empires"), Some(18));
        assert_eq!(theme_index("scifi"), Some(19));
        assert_eq!(theme_index("chinese"), Some(20));
        assert_eq!(theme_index("indian"), Some(21));
        assert_eq!(theme_index("logic"), Some(22));
        assert_eq!(theme_index("fantasy-works"), Some(23));
        assert_eq!(theme_index("arabic"), Some(24));
        assert_eq!(theme_index("scifi-works"), Some(25));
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
            let names: Vec<_> = theme.tiers_for(11).map(|t| t.name).collect();
            assert_eq!(names.join("|"), before, "{}", theme.id);
            // An 11-tier theme has no tier to skip and no 12-tier boards.
            let Some(extra) = theme.extra_tier else {
                assert_eq!(theme.tiers.len(), 11, "{}", theme.id);
                continue;
            };
            let all: Vec<_> = theme.tiers_for(12).map(|t| t.name).collect();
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
        assert_eq!(scale.fact(2, 11), scale.facts[2]);
    }

    #[test]
    fn eleven_tier_themes_use_every_tier_in_order() {
        let eleven = &MIXED[ELEVEN];
        for rank in 1..=11 {
            assert_eq!(eleven.tier_index(rank, 11), rank as usize - 1);
            assert_eq!(eleven.fact(rank, 11), eleven.facts[rank as usize - 1]);
        }
        let names: Vec<_> = eleven.tiers_for(11).map(|t| t.name).collect();
        assert_eq!(names.join(""), "ABCDEFGHIJK");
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
            // Cycling skips it, both from the theme before it and after it.
            assert!(game.cycle_theme(&Unlocks::every_theme()));
            assert_eq!(game.theme, 2);
            assert!(game.cycle_theme(&Unlocks::every_theme()));
            assert_eq!(game.theme, 0);
        }
        // On a 4x4 board it can.
        let mut game = Game::new(1, 0).with_themes(&MIXED);
        assert!(game.theme_fits(ELEVEN));
        assert!(game.cycle_theme(&Unlocks::every_theme()));
        assert_eq!(game.theme().id, "eleven");
        game.set_theme(2);
        game.set_theme(ELEVEN);
        assert_eq!(game.theme, ELEVEN);
    }

    #[test]
    fn cycling_with_no_other_theme_that_fits_changes_nothing() {
        static ALONE: Mode = Mode {
            id: "alone",
            name: "Alone",
            size: 5,
            blocked: 0,
            spawns: 1,
            top_rank: 12,
        };
        let mut game = Game::with_mode(1, 0, &ALONE).with_themes(&MIXED[..2]);
        assert!(!game.cycle_theme(&Unlocks::every_theme()));
        assert_eq!(game.theme, 0);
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
        // The terminal loads the board, then the theme.
        let mut game = Game::with_mode(1, 0, &MODES[2]).with_themes(&MIXED);
        game.set_theme(ELEVEN);
        assert_eq!(game.theme, 0);
        // The web page sets the theme on the default board, then restores the board.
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
            assert_eq!(mode_index(mode.id), MODES.iter().position(|m| m == mode));
        }
        let ids: std::collections::HashSet<_> = MODES.iter().map(|m| m.id).collect();
        assert_eq!(ids.len(), MODES.len());
        assert_eq!(mode_index("4x4"), Some(0));
        assert_eq!(mode_index("5x5"), Some(1));
        let five = &MODES[1];
        assert_eq!(
            (five.size, five.blocked, five.spawns, five.top_rank),
            (5, 1, 2, 12)
        );
        assert_eq!(mode_index("6x6"), Some(2));
        let six = &MODES[2];
        assert_eq!(
            (six.size, six.blocked, six.spawns, six.top_rank),
            (6, 2, 2, 12)
        );
        assert_eq!(mode_index("nope"), None);
    }

    #[test]
    fn theme_switch_rule() {
        let mut game = Game::new(1, 0);
        assert!(game.can_switch_theme()); // before the first move
        game.board = row([1, 1, 0, 0]);
        game.try_move(Left);
        assert_eq!(game.moves, 1);
        assert!(!game.can_switch_theme()); // mid-game
        assert!(!game.cycle_theme(&everything()));
        assert_eq!(game.theme, 0);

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

    /// A player who has unlocked every node in the theme tree.
    fn everything() -> Unlocks {
        let mut unlocks = Unlocks::new();
        unlocks.earn(u32::MAX);
        while let Some(node) = unlocks.cheapest_affordable() {
            unlocks.unlock(node);
        }
        unlocks
    }

    #[test]
    fn switching_keeps_board_and_score() {
        let mut game = Game::new(1, 0);
        game.board = row([3, 2, 0, 0]);
        game.score = 77;
        let board = game.board;
        // Cycling visits every theme in the tree in order, then wraps back to
        // the first.
        let unlocks = everything();
        let available: Vec<_> = (0..THEMES.len())
            .filter(|&i| game.theme_available(i, &unlocks))
            .collect();
        for &theme in available.iter().skip(1).chain(&available[..1]) {
            assert!(game.cycle_theme(&unlocks));
            assert_eq!(game.theme, theme);
        }
        assert_eq!((game.board, game.score), (board, 77));
        game.set_theme(99);
        assert_eq!(game.theme, 0);
    }

    #[test]
    fn cycling_skips_locked_themes() {
        let mut game = Game::new(1, 0);
        let mut unlocks = Unlocks::new();
        assert!(!game.cycle_theme(&unlocks), "only the root is unlocked");
        assert_eq!(game.theme, 0);
        unlocks.earn(1000);
        let fantasy = tree::node_index("fantasy").unwrap();
        assert!(unlocks.unlock(fantasy));
        let fantasy_theme = theme_index("fantasy").unwrap();
        assert!(game.theme_available(fantasy_theme, &unlocks));
        assert!(!game.theme_available(theme_index("minerals").unwrap(), &unlocks));
        assert!(!game.theme_available(THEMES.len(), &unlocks));
        assert!(game.cycle_theme(&unlocks));
        assert_eq!(game.theme, fantasy_theme);
        assert!(game.cycle_theme(&unlocks));
        assert_eq!(game.theme, 0);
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
            assert_eq!(tile_value(rank), 2u32.pow(rank as u32 - 1));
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
    fn score_is_value_of_created_tile() {
        assert_eq!(slide(&row([1, 1, 3, 3]), Left, T).gained, 2 + 8);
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
        game.board = row([1, 1, 0, 0]);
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
