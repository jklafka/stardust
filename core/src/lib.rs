//! The rules of the game, independent of the terminal.

pub const SIZE: usize = 4;

pub struct Tier {
    pub name: &'static str,
    pub glyph: char,
    /// xterm-256 background.
    pub bg: u8,
    /// xterm-256 foreground.
    pub fg: u8,
}

const fn tier(name: &'static str, glyph: char, bg: u8, fg: u8) -> Tier {
    Tier {
        name,
        glyph,
        bg,
        fg,
    }
}

pub const MAX_RANK: u8 = 11;

/// A set of names, glyphs and colors for the tiles. Themes change only how the
/// game looks: rules, scoring and tile ranks are the same in every theme.
pub struct Theme {
    /// Stable identifier, used when saving the choice.
    pub id: &'static str,
    pub name: &'static str,
    pub win_message: &'static str,
    /// Index + 1 is the tile's rank. Two tiles of rank n merge into rank n + 1.
    pub tiers: [Tier; MAX_RANK as usize],
    /// One short, true fact about each tier, in tier order. The web version
    /// shows them so a theme can teach something.
    pub facts: [&'static str; MAX_RANK as usize],
}

impl Theme {
    /// The tier for a rank from 1 to `MAX_RANK`.
    pub fn tier(&self, rank: u8) -> &Tier {
        &self.tiers[rank as usize - 1]
    }
}

/// The longest fact, in characters, so it fits in two or three lines on a phone.
pub const MAX_FACT_CHARS: usize = 90;

/// Every theme. The first is the default.
pub const THEMES: [Theme; 10] = [
    // The web version draws these tiers as sprites. See web/src/sprites/.
    Theme {
        id: "scale",
        name: "Scale",
        win_message: "You made a Universe!",
        tiers: [
            tier("Atom", '🔬', 252, 16),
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
        facts: [
            "Typical atoms are 0.1 to 0.5 nanometers wide, too small to see with a light microscope.",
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
    Theme {
        id: "plants",
        name: "Plants",
        win_message: "You grew an Oak!",
        tiers: [
            tier("Seed", '🌰', 252, 16),
            tier("Sprout", '🌱', 229, 16),
            tier("Clover", '🍀', 117, 16),
            tier("Herb", '🌿', 130, 231),
            tier("Tulip", '🌷', 194, 16),
            tier("Sunflower", '🌻', 25, 231),
            tier("Bamboo", '🎍', 53, 231),
            tier("Cactus", '🌵', 167, 16),
            tier("Palm", '🌴', 223, 16),
            tier("Pine", '🌲', 189, 16),
            tier("Oak", '🌳', 220, 16),
        ],
        facts: [
            "A date palm seed about 2,000 years old was sprouted in 2005 and grew into a healthy tree.",
            "Its first leaves, called cotyledons, come from the seed and often look unlike later ones.",
            "Its roots host bacteria that pull nitrogen from the air, which enriches the soil.",
            "Botanically, it means any plant without woody stems, so even banana plants qualify.",
            "Rare bulbs sold for extraordinary prices in the Dutch Republic's mania of the 1630s.",
            "Young ones turn to follow the sun each day, but mature flower heads stay facing east.",
            "It's a grass, and some species can grow almost a meter in a single day.",
            "Its spines are modified leaves, and its green stem does the photosynthesis instead.",
            "A coconut can float for months at sea and still sprout, carrying palms to far islands.",
            "A bristlecone in California is about 4,800 years old, among the oldest trees on Earth.",
            "A mature tree can drop thousands of acorns a year, feeding jays, squirrels and deer.",
        ],
    },
    // The web version draws these tiers as sprites. See web/src/sprites/.
    Theme {
        id: "fantasy",
        name: "Fantasy",
        win_message: "You trained a Wizard!",
        tiers: [
            tier("Bard", '🎻', 187, 16),
            tier("Rogue", '🥷', 109, 16),
            tier("Fighter", '🤺', 60, 231),
            tier("Ranger", '🏹', 180, 16),
            tier("Monk", '🥋', 30, 231),
            tier("Barbarian", '🪓', 24, 231),
            tier("Druid", '🌿', 222, 16),
            tier("Cleric", '📿', 132, 231),
            tier("Warlock", '💀', 139, 16),
            tier("Paladin", '🏰', 88, 231),
            tier("Wizard", '🧙', 229, 16),
        ],
        facts: [
            "In Celtic lands, they trained for years to keep history and family lines in verse.",
            "Tudor laws named vagrants this; they could be whipped or burned through the ear.",
            "The oldest known European fencing manual, Royal Armouries Ms. I.33, dates to about 1300.",
            "In medieval England, they patrolled the edges of royal forests, guarding the king's game.",
            "China's Shaolin Temple, founded around 495 CE, became famous for its martial arts.",
            "Ancient Greeks called non-Greek speakers barbaroi, as their speech sounded like 'bar-bar'.",
            "Julius Caesar wrote that Celtic priests trained up to 20 years, learning verse by heart.",
            "It shares a Latin root with 'clerk', since medieval clergy were often the literate few.",
            "From Old English wærloga, meaning 'oath-breaker', not from any word for magic.",
            "The word first meant Charlemagne's twelve legendary peers, like Roland, in medieval epics.",
            "The word first meant a wise man or sage, from Middle English 'wys', meaning wise.",
        ],
    },
    // Two of each note value last as long as the next. The web version draws
    // these tiers as sprites.
    Theme {
        id: "notes",
        name: "Notes",
        win_message: "You wrote a Maxima!",
        tiers: [
            tier("128th", '🎵', 254, 16),
            tier("64th", '🎶', 195, 16),
            tier("32nd", '🥁', 189, 16),
            tier("16th", '🎸', 153, 16),
            tier("Eighth", '🎷', 158, 16),
            tier("Quarter", '🎺', 193, 16),
            tier("Half", '🪗', 230, 16),
            tier("Whole", '🎻', 223, 16),
            tier("Breve", '🎹', 217, 16),
            tier("Longa", '🔔', 182, 16),
            tier("Maxima", '🎼', 221, 16),
        ],
        facts: [
            "It lasts 1/128 of a whole note and has five flags, so it turns up mostly in fast runs.",
            "Drawn with four flags or beams, sixteen of them fit in one quarter-note beat.",
            "British musicians call it a demisemiquaver. Eight of them fill one quarter-note beat.",
            "British musicians call it a semiquaver. Four of them fill one quarter-note beat.",
            "It has one flag, and British musicians call it a quaver. Two fill one quarter-note beat.",
            "In 4/4 time it gets one beat, so four fill a bar. British musicians call it a crotchet.",
            "A hollow head with a stem, it lasts two beats in 4/4 time. In Britain it's called a minim.",
            "A hollow head with no stem, it fills a whole bar of 4/4 time. In Britain it's a semibreve.",
            "Its name means 'short', because it was once the short note. It's worth two whole notes.",
            "Medieval music's 'long' note: a square head with a stem, worth two or three breves.",
            "The longest medieval note value, worth two or three longas. It faded out by the 1600s.",
        ],
    },
    // The web version draws these tiers as sprites too. The middle tiers are
    // the Mohs hardness scale, between the softest and hardest forms of carbon.
    Theme {
        id: "minerals",
        name: "Minerals",
        win_message: "You made a Diamond!",
        tiers: [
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
            tier("Diamond", '💎', 231, 16),
        ],
        facts: [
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
            "Mohs 10, the hardest natural mineral, yet it's pure carbon, just like soft graphite.",
        ],
    },
    // The web version draws these tiers as sprites too. See web/src/sprites/.
    Theme {
        id: "fusion",
        name: "Fusion",
        win_message: "You forged Uranium!",
        tiers: [
            tier("Quark", '✨', 54, 231),
            tier("Proton", '🔴', 217, 16),
            tier("Hydrogen", '💧', 153, 16),
            tier("Helium", '🎈', 229, 16),
            tier("Carbon", '💎', 240, 231),
            tier("Oxygen", '💨', 39, 16),
            tier("Neon", '🏮', 202, 16),
            tier("Silicon", '💻', 60, 231),
            tier("Iron", '🔩', 130, 231),
            tier("Gold", '🪙', 220, 16),
            tier("Uranium", '🟢', 22, 231),
        ],
        facts: [
            "In the first few millionths of a second after the Big Bang, they roamed free in a plasma.",
            "Quarks joined in threes to make these about a millionth of a second after the Big Bang.",
            "Its atoms formed about 380,000 years after the Big Bang, when nuclei captured electrons.",
            "Most formed in the Big Bang's first few minutes, and stars like the Sun still make more.",
            "Aging stars make it by fusing three helium nuclei at once, in the triple-alpha process.",
            "Stars make it by adding a helium nucleus to carbon. It's the third most common element.",
            "Stars over about eight times the Sun's mass make it by fusing carbon late in their lives.",
            "Massive stars make it by fusing oxygen, then fuse it into iron in about their last day.",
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
        tiers: [
            tier("Transistor", '🔌', 28, 231),
            tier("Logic gate", '🚪', 71, 16),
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
        facts: [
            "A switch with no moving parts, made at Bell Labs in 1947. Chips now hold billions.",
            "Turns on/off inputs into an output. NAND alone can build every other gate.",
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
        tiers: [
            tier("Cave art", '🦬', 94, 231),
            tier("Cuneiform", '🧱', 109, 16),
            tier("Alphabet", '🔤', 179, 16),
            tier("Paper", '📜', 131, 231),
            tier("Printing", '📰', 189, 16),
            tier("Telegraph", '📨', 29, 231),
            tier("Telephone", '📞', 223, 16),
            tier("Radio", '📻', 152, 16),
            tier("Television", '📺', 61, 231),
            tier("Internet", '🌐', 217, 16),
            tier("Smartphone", '📱', 220, 16),
        ],
        facts: [
            "Muna, Indonesia: a hand stencil at least 67,800 years old, the oldest dated so far",
            "Sumer, about 3200 BCE: reed wedges pressed into wet clay, at first to keep accounts",
            "Phoenicia, about 1000 BCE: 22 letters for sounds, ancestor of the Greek and Latin ones",
            "China, 105 CE: Cai Lun made sheets from bark, hemp, rags and fishnets; older scraps exist",
            "Mainz, about 1440: Gutenberg's press and metal type made books cheaper and spread ideas",
            "1844: Samuel Morse sent \"What hath God wrought\" from Washington to Baltimore",
            "1876: Alexander Graham Bell patented it, and days later said \"Mr. Watson, come here\"",
            "1901: Marconi reported hearing Morse \"S\" sent across the Atlantic to Newfoundland",
            "London, 1926: John Logie Baird showed moving faces to Royal Institution members",
            "1969: ARPANET's first message, from UCLA, crashed after two letters: \"LO\"",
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
        tiers: [
            tier("Algae", '🌊', 31, 231),
            tier("Liverwort", '🍀', 180, 16),
            tier("Clubmoss", '🪴', 229, 16),
            tier("Fern", '🌿', 189, 16),
            tier("Horsetail", '🎋', 223, 16),
            tier("Seed fern", '🌰', 66, 231),
            tier("Moss", '🌱', 145, 16),
            tier("Conifer", '🌲', 153, 16),
            tier("Cycad", '🌴', 222, 16),
            tier("Ginkgo", '🍂', 60, 231),
            tier("Flower", '🌸', 24, 231),
        ],
        facts: [
            "Green seaweeds left fossils about a billion years ago. Land plants evolved from their kin.",
            "Spores like its own, about 470 million years old, are the oldest known land plant fossils.",
            "Among the first plants with veins to carry water, over 420 million years ago.",
            "Around for at least 380 million years. Its new leaves unroll from coiled fiddleheads.",
            "Known since the Late Devonian. Its stems are gritty with silica, once used to scrub pots.",
            "Bore the first seeds, over 360 million years ago, letting plants spread away from water.",
            "An old line, but fragile: its first sure fossils are only about 330 million years old.",
            "Appeared about 310 million years ago. Its seeds sit bare on cone scales, not in a fruit.",
            "Known from about 280 million years ago. Its sperm cells swim to the egg, like a fern's.",
            "Only one species is left, its fan leaves much like those in Jurassic fossils.",
            "Pollen first appears about 135 million years ago. Now about 9 in 10 plant species flower.",
        ],
    },
    // Chinese dynasties in order, skipping the periods of division between
    // them. Xia is left out because archaeology hasn't confirmed it. The web
    // version draws these tiers as sprites too. See web/src/sprites/.
    Theme {
        id: "dynasties",
        name: "Dynasties",
        win_message: "You reached the Qing!",
        tiers: [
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
        facts: [
            "c. 1600–1046 BCE. Oracle bones hold China's oldest writing. The earlier Xia is unproven.",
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
];

/// The index of the theme with this id.
pub fn theme_index(id: &str) -> Option<usize> {
    THEMES.iter().position(|theme| theme.id == id)
}

/// Tile ranks, with 0 for an empty cell.
pub type Board = [[u8; SIZE]; SIZE];
/// (row, column)
pub type Cell = (usize, usize);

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
    /// The board after the move, before a new tile spawns.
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

/// Applies a move. Each tile merges at most once; top-rank tiles never merge.
pub fn slide(board: &Board, direction: Direction) -> MoveResult {
    let mut result = MoveResult {
        board: [[0; SIZE]; SIZE],
        slides: Vec::new(),
        merged: Vec::new(),
        gained: 0,
    };
    for line in 0..SIZE {
        // Cells ordered from the wall the tiles are moving toward.
        let cell_at = |i: usize| match direction {
            Direction::Up => (i, line),
            Direction::Down => (SIZE - 1 - i, line),
            Direction::Left => (line, i),
            Direction::Right => (line, SIZE - 1 - i),
        };
        let mut target = 0;
        let mut mergeable = false; // Can the tile just placed still accept a merge?
        for i in 0..SIZE {
            let from = cell_at(i);
            let rank = board[from.0][from.1];
            if rank == 0 {
                continue;
            }
            let previous = (target > 0).then(|| cell_at(target - 1));
            let to = match previous {
                Some(to) if mergeable && rank < MAX_RANK && result.board[to.0][to.1] == rank => {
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

/// False only when the grid is full and no neighbours can combine.
pub fn has_moves(board: &Board) -> bool {
    for r in 0..SIZE {
        for c in 0..SIZE {
            let rank = board[r][c];
            if rank == 0 {
                return true;
            }
            if rank < MAX_RANK
                && ((c + 1 < SIZE && board[r][c + 1] == rank)
                    || (r + 1 < SIZE && board[r + 1][c] == rank))
            {
                return true;
            }
        }
    }
    false
}

/// SplitMix64. Tile placement needs variety, not cryptographic strength.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    fn below(&mut self, limit: usize) -> usize {
        (self.next() % limit as u64) as usize
    }
}

pub struct Game {
    pub board: Board,
    pub score: u32,
    pub best: u32,
    /// The top tile has been made.
    pub won: bool,
    /// The player acknowledged the win message and kept playing.
    pub continued: bool,
    /// Moves made in this game.
    pub moves: u32,
    /// Index into `THEMES`.
    pub theme: usize,
    rng: Rng,
}

impl Game {
    pub fn new(seed: u64, best: u32) -> Self {
        let mut game = Game {
            board: [[0; SIZE]; SIZE],
            score: 0,
            best,
            won: false,
            continued: false,
            moves: 0,
            theme: 0,
            rng: Rng(seed),
        };
        game.reset();
        game
    }

    /// Starts a new game, keeping the best score.
    pub fn reset(&mut self) {
        self.board = [[0; SIZE]; SIZE];
        self.score = 0;
        self.won = false;
        self.continued = false;
        self.moves = 0;
        self.spawn();
        self.spawn();
    }

    pub fn theme(&self) -> &'static Theme {
        &THEMES[self.theme]
    }

    /// Chooses a theme by index. Out-of-range values are ignored.
    pub fn set_theme(&mut self, index: usize) {
        if index < THEMES.len() {
            self.theme = index;
        }
    }

    /// Themes may change before the first move, when the game is over, and
    /// while the win message shows, but not once the player is mid-game.
    pub fn can_switch_theme(&self) -> bool {
        self.moves == 0 || self.over() || self.showing_win()
    }

    /// Moves to the next theme if switching is allowed. Returns true if it
    /// changed. The board and score are never touched.
    pub fn cycle_theme(&mut self) -> bool {
        if !self.can_switch_theme() {
            return false;
        }
        self.theme = (self.theme + 1) % THEMES.len();
        true
    }

    pub fn spawn(&mut self) -> Option<Cell> {
        let mut empty = Vec::with_capacity(SIZE * SIZE);
        for r in 0..SIZE {
            for c in 0..SIZE {
                if self.board[r][c] == 0 {
                    empty.push((r, c));
                }
            }
        }
        if empty.is_empty() {
            return None;
        }
        let (r, c) = empty[self.rng.below(empty.len())];
        self.board[r][c] = if self.rng.below(10) == 0 { 2 } else { 1 };
        Some((r, c))
    }

    pub fn over(&self) -> bool {
        !has_moves(&self.board)
    }

    pub fn highest(&self) -> u8 {
        self.board.iter().flatten().copied().max().unwrap_or(0)
    }

    pub fn showing_win(&self) -> bool {
        self.won && !self.continued
    }

    /// Returns the move and the spawned cell, or None if nothing could move.
    pub fn try_move(&mut self, direction: Direction) -> Option<(MoveResult, Option<Cell>)> {
        let result = slide(&self.board, direction);
        if !result.changed() {
            return None;
        }
        self.board = result.board;
        self.score += result.gained;
        self.moves += 1;
        self.best = self.best.max(self.score);
        if !self.won && self.highest() == MAX_RANK {
            self.won = true;
        }
        let spawned = self.spawn();
        Some((result, spawned))
    }
}

#[cfg(test)]
mod tests {
    use super::Direction::*;
    use super::*;

    const T: u8 = MAX_RANK;
    const FULL: Board = [[1, 2, 1, 2], [2, 1, 2, 1], [1, 2, 1, 2], [2, 1, 2, 1]];

    fn row(line: [u8; 4]) -> Board {
        [line, [0; 4], [0; 4], [0; 4]]
    }

    fn slid(line: [u8; 4], direction: Direction) -> [u8; 4] {
        slide(&row(line), direction).board[0]
    }

    fn count(board: &Board) -> usize {
        board.iter().flatten().filter(|&&rank| rank != 0).count()
    }

    fn total(board: &Board) -> u32 {
        board
            .iter()
            .flatten()
            .filter(|&&rank| rank != 0)
            .map(|&rank| tile_value(rank))
            .sum()
    }

    #[test]
    fn every_theme_has_eleven_unique_tiers_that_fit() {
        assert_eq!(THEMES[0].id, "scale");
        assert_eq!(THEMES[1].id, "plants");
        assert_eq!(THEMES[2].id, "fantasy");
        assert_eq!(THEMES[3].id, "notes");
        assert_eq!(THEMES[4].id, "minerals");
        assert_eq!(THEMES[5].id, "fusion");
        assert_eq!(THEMES[6].id, "computing");
        assert_eq!(THEMES[7].id, "messages");
        assert_eq!(THEMES[8].id, "botany");
        assert_eq!(THEMES[9].id, "dynasties");
        for theme in &THEMES {
            assert_eq!(theme.tiers.len(), MAX_RANK as usize);
            let names: std::collections::HashSet<_> = theme.tiers.iter().map(|t| t.name).collect();
            let glyphs: std::collections::HashSet<_> =
                theme.tiers.iter().map(|t| t.glyph).collect();
            let backgrounds: std::collections::HashSet<_> =
                theme.tiers.iter().map(|t| t.bg).collect();
            assert_eq!((names.len(), glyphs.len(), backgrounds.len()), (11, 11, 11));
            for tier in &theme.tiers {
                assert!(tier.name.len() <= 10, "{}", tier.name);
                assert_ne!(tier.fg, tier.bg);
            }
            for fact in &theme.facts {
                assert!(!fact.is_empty(), "{} has an empty fact", theme.id);
                assert!(fact.chars().count() <= MAX_FACT_CHARS, "{fact}");
                assert_eq!(fact.trim(), *fact, "{fact}");
            }
            assert_eq!(theme.tier(1).name, theme.tiers[0].name);
            assert_eq!(theme.tier(MAX_RANK).name, theme.tiers[10].name);
        }
        let ids: std::collections::HashSet<_> = THEMES.iter().map(|t| t.id).collect();
        assert_eq!(ids.len(), THEMES.len());
        assert_eq!(THEMES[0].win_message, "You made a Universe!");
        assert_eq!(THEMES[1].win_message, "You grew an Oak!");
        assert_eq!(THEMES[2].win_message, "You trained a Wizard!");
        assert_eq!(THEMES[3].win_message, "You wrote a Maxima!");
        assert_eq!(THEMES[4].win_message, "You made a Diamond!");
        assert_eq!(THEMES[5].win_message, "You forged Uranium!");
        assert_eq!(THEMES[6].win_message, "You built the Internet!");
        assert_eq!(THEMES[7].win_message, "You built a Smartphone!");
        assert_eq!(THEMES[8].win_message, "You grew a Flower!");
        assert_eq!(THEMES[9].win_message, "You reached the Qing!");
        assert_eq!(theme_index("scale"), Some(0));
        assert_eq!(theme_index("plants"), Some(1));
        assert_eq!(theme_index("fantasy"), Some(2));
        assert_eq!(theme_index("notes"), Some(3));
        assert_eq!(theme_index("minerals"), Some(4));
        assert_eq!(theme_index("fusion"), Some(5));
        assert_eq!(theme_index("computing"), Some(6));
        assert_eq!(theme_index("messages"), Some(7));
        assert_eq!(theme_index("botany"), Some(8));
        assert_eq!(theme_index("dynasties"), Some(9));
        assert_eq!(theme_index("nope"), None);
    }

    #[test]
    fn theme_switch_rule() {
        let mut game = Game::new(1, 0);
        assert!(game.can_switch_theme()); // before the first move
        game.board = row([1, 1, 0, 0]);
        game.try_move(Left);
        assert_eq!(game.moves, 1);
        assert!(!game.can_switch_theme()); // mid-game
        assert!(!game.cycle_theme());
        assert_eq!(game.theme, 0);

        game.board = FULL; // game over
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
    fn switching_keeps_board_and_score() {
        let mut game = Game::new(1, 0);
        game.board = row([3, 2, 0, 0]);
        game.score = 77;
        let board = game.board;
        // Cycling visits every theme in order, then wraps back to the first.
        for theme in THEMES.iter().skip(1).chain(&THEMES[..1]) {
            assert!(game.cycle_theme());
            assert_eq!(game.theme().id, theme.id);
        }
        assert_eq!((game.board, game.score), (board, 77));
        game.set_theme(99);
        assert_eq!(game.theme, 0);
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
    fn all_directions() {
        let board = [[0, 0, 0, 0], [0, 1, 0, 0], [0, 1, 0, 0], [0, 0, 0, 0]];
        assert_eq!(slide(&board, Up).board[0][1], 2);
        assert_eq!(slide(&board, Down).board[3][1], 2);
        let left = slide(&board, Left).board;
        assert_eq!((left[1][0], left[2][0]), (1, 1));
        let right = slide(&board, Right).board;
        assert_eq!((right[1][3], right[2][3]), (1, 1));
    }

    #[test]
    fn score_is_value_of_created_tile() {
        assert_eq!(slide(&row([1, 1, 3, 3]), Left).gained, 2 + 8);
    }

    #[test]
    fn blocked_move_is_unchanged() {
        assert!(!slide(&row([1, 2, 3, 4]), Left).changed());
        assert!(!slide(&row([T, T, 0, 0]), Left).changed());
    }

    #[test]
    fn empty_cell_means_moves() {
        let mut board = FULL;
        board[2][2] = 0;
        assert!(has_moves(&board));
    }

    #[test]
    fn full_board_without_pairs_is_over() {
        // Every diagonal in FULL matches, so diagonal pairs don't count either.
        assert!(!has_moves(&FULL));
    }

    #[test]
    fn horizontal_and_vertical_pairs_keep_playing() {
        let mut board = FULL;
        board[3][3] = board[3][2];
        assert!(has_moves(&board));
        let mut board = FULL;
        board[3][3] = board[2][3];
        assert!(has_moves(&board));
    }

    #[test]
    fn adjacent_top_tiles_do_not_count_as_a_move() {
        let mut board = FULL;
        board[0][0] = T;
        board[0][1] = T;
        board[1][0] = 3;
        board[1][1] = 4;
        assert!(!has_moves(&board));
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
            game.board = [[0; SIZE]; SIZE];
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
    fn move_spawns_one_tile_and_scores() {
        let mut game = Game::new(1, 0);
        game.board = row([1, 1, 0, 0]);
        let (_, spawned) = game.try_move(Left).unwrap();
        assert!(spawned.is_some());
        assert_eq!((game.score, game.best), (2, 2));
        assert_eq!(count(&game.board), 2);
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
        for seed in 0..50 {
            let mut game = Game::new(seed, 0);
            let mut chooser = Rng(seed);
            let mut moves = 0;
            while !game.over() {
                moves += 1;
                assert!(moves < 100_000, "seed {seed} did not finish");
                let before = total(&game.board);
                let direction = [Up, Down, Left, Right][chooser.below(4)];
                if let Some((result, spawned)) = game.try_move(direction) {
                    // Merging conserves total value, so only the spawn adds to it.
                    assert_eq!(total(&result.board), before);
                    let (r, c) = spawned.unwrap();
                    assert!(matches!(game.board[r][c], 1 | 2));
                }
            }
            assert_eq!(count(&game.board), SIZE * SIZE);
        }
    }
}
