# Stardust

[![CI](https://github.com/jklafka/stardust/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/jklafka/stardust/actions/workflows/ci.yml)

**[Play Stardust in your browser at stardust.jklafka.cloud](https://stardust.jklafka.cloud)**

A game in the style of 2048, for your terminal or your browser. Slide tiles around a 4x4 grid and merge matching ones to build your way from a single Atom to a whole Universe.

## Getting started

### In a terminal

You need [Rust](https://www.rust-lang.org/tools/install) (recent stable) on macOS or Linux, and a terminal with 256-color and emoji support. Windows isn't supported in the terminal.

```sh
git clone https://github.com/jklafka/stardust.git
cd stardust
cargo run --release
```

The built game is at `target/release/stardust`, and it runs without Rust installed.

### In a browser

Play the live site at <https://stardust.jklafka.cloud>. It has swipe controls for phones, and your game in progress is saved in the browser, so a refresh doesn't lose it.

To run your own copy, the web version compiles the same game rules to WebAssembly. You need [rustup](https://rustup.rs) (Homebrew's `rust` formula can't compile to WebAssembly), and the page must be served over HTTP rather than opened as a file:

```sh
rustup toolchain install stable --target wasm32-unknown-unknown
./web/build.sh
python3 -m http.server -d web/www 8000
```

Then open <http://localhost:8000>. After building, `web/www` is a complete static site that any web host can serve.

## How to play

Every move slides all the tiles as far as they can go in one direction. When two matching tiles collide, they merge into the next tile up, and a new tile of one of the two lowest ranks (an Atom or Cell in the default Scale theme) then appears in an empty cell.

Make the top tile (a Universe in the Scale theme) to win, then keep playing for a higher score if you like. The game ends when the grid is full and no neighboring tiles can merge.

| Input | Action |
|---|---|
| Arrow keys, `w` `a` `s` `d`, or `i` `j` `k` `l` (either case) | Move tiles: `w`/`i` up, `s`/`k` down, `a`/`j` left, `d`/`l` right |
| Mouse drag or swipe | Move tiles in the direction of the drag |
| `n` | Start a new game immediately |
| `c` | Keep playing after winning |
| `t` | In the terminal, switch to the next unlocked theme. Only works before the first move, while the win message shows, or after the game ends. On the web, open the theme tree |
| `u` | Open the theme tree (terminal only). `w`/`s` or Up/Down pick a theme, Enter unlocks or uses it, and `u` closes it |
| `q` or Ctrl-C | Quit (terminal only) |

In a terminal, swipes only work if your terminal app sends touch as mouse input, which depends on the app. While the terminal version is running, it captures the mouse, so you can't select text in the usual way.

### Tetris

Stardust also has Tetris: choose it with the Board button, or `b` in either version. Pieces fall into a 10x20 well, and full rows clear, as in standard Tetris. The theme still matters: each piece is drawn as one of the theme's tiles, and every 10 lines you go up a level, which is a step up the theme's tiles. Reaching level 12, the top tile, shows the theme's win message, and you can keep playing. Pieces stop speeding up after level 8.

| Input | Action |
|---|---|
| Left and right arrows, `a` `d`, or `j` `l` | Move the piece. Hold to keep moving |
| Up arrow, `w`, `i` or `x` | Turn clockwise |
| `z` | Turn counterclockwise |
| Down arrow, `s` or `k` | Drop faster |
| Space | Drop all the way |
| `c`, or Shift on the web | Hold the piece for later, once per piece |
| `p`, or Esc on the web | Pause |
| Drag, tap, flick down, swipe up | Move, turn, drop, hold. In a terminal, a swipe acts when it ends |

Pieces don't start falling until your first key or tap, so you can pick a theme first. On the web, the game pauses on its own if you switch away from the page. A terminal can't tell when a key is let go, so held keys repeat at your system's key-repeat speed.

### Tiles

Merging two tiles of one rank makes one tile of the next rank, and scores the points shown for the new tile. The top tile can't merge, so two of them can't combine.

The game has these themes: Scale, Fantasy, Minerals, Fusion, Computing, Messages, Botany, Fossils, Hominins, Dynasties, Phonemes, Databases, Indo-Euro, Theories, Syntax, Thinkers, Greeks, 1789, Ciphers, Empires, Sci-Fi, Sages, Indian, Logic, Tales, Falsafa and Futures. They change only the names and pictures of the tiles. Press `t` to switch, when the game allows it. The points are the same in every theme. On the web, each tier also has a short fact, shown under the tier list. The web version also lets you pick the page's colors at any time with the Colors button next to the theme: Stardust Night, Dracula, Gruvbox Dark, Catppuccin Mocha, Catppuccin Latte, or Auto, which follows your device's light or dark setting.

### Theme tree and stardust

At first only Scale is unlocked. Merging tiles earns stardust ✨: a merge that makes a tile of rank 6 earns 1, and each rank above that earns twice as much, so rank 11 earns 32. A decent 4×4 game earns about 100. Spend stardust in the theme tree to unlock themes, which branch out from Scale:

- **Science:** Scale → Fusion (100) → Minerals (250) → Ciphers (500)
- **Life:** Botany (100) → Fossils (250) → Hominins (500)
- **History:** Dynasties (100) → Empires (250) → 1789 (500)
- **Fiction:** Fantasy (100) → Sci-Fi (250) → Futures (500), and Fantasy → Tales (250)
- **Technology:** Computing (100) → Databases (250)
- **Language:** Phonemes (100) → Indo-Euro (250) → Theories (500), Phonemes → Syntax (250, 4×4 only), and Messages (100)
- **Philosophy:** Greeks (100) → Falsafa (250) → Thinkers (500) → Logic (1000), Greeks → Sages (250), and Greeks → Indian (250)

A theme can be unlocked once the one before it is, at any time, even mid-game. A theme you've unlocked stays unlocked even if the tree changes what comes before it. The Notes theme has been retired, and players who had unlocked it get its 100 stardust back. Stardust adds up across games and boards. On the web, the theme button shows your stardust and opens the tree. In the terminal, the panel shows it, and `u` opens the tree. On the web, each tier also has a short fact, shown under the tier list. The web version also lets you pick the page's colors at any time with the Colors button next to the theme: Stardust Night, Dracula, Gruvbox Dark, Catppuccin Mocha, Catppuccin Latte, or Auto, which follows your device's light or dark setting.

#### Scale

From tiny to vast, each tile much bigger than the last. The web version draws each one as a 16-bit style pixel-art sprite. The terminal's tiles are too small for sprites, so it uses the emoji shown here.

| Rank | Tile | Points |
|---:|---|---:|
| 1 | 🔬 Atom | Starting tile |
| 2 | 🦠 Cell | 2 |
| 3 | 🦗 Flea | 4 |
| 4 | 🐁 Mouse | 8 |
| 5 | 🧍 Human | 16 |
| 6 | 🐋 Whale | 32 |
| 7 | 🗻 Mountain | 64 |
| 8 | 🌍 Planet | 128 |
| 9 | ⭐ Star | 256 |
| 10 | 🌀 Galaxy | 512 |
| 11 | 🌌 Universe | 1024 |

#### Fantasy

The web version draws each class as a 16-bit style pixel-art sprite. The terminal's tiles are too small for sprites, so it uses the emoji shown here.

| Rank | Tile | Points |
|---:|---|---:|
| 1 | 🎻 Bard | Starting tile |
| 2 | 🥷 Rogue | 2 |
| 3 | 🤺 Fighter | 4 |
| 4 | 🏹 Ranger | 8 |
| 5 | 🥋 Monk | 16 |
| 6 | 🪓 Barbarian | 32 |
| 7 | 🌿 Druid | 64 |
| 8 | 📿 Cleric | 128 |
| 9 | 💀 Warlock | 256 |
| 10 | 🏰 Paladin | 512 |
| 11 | 🧙 Wizard | 1024 |

#### Minerals

The middle tiles are the Mohs hardness scale, from Talc to Corundum, between the softest and hardest forms of carbon. Like Fantasy, the web version draws each mineral as a pixel-art sprite, and the terminal uses the emoji shown here.

| Rank | Tile | Points |
|---:|---|---:|
| 1 | 🪨 Graphite | Starting tile |
| 2 | 🧼 Talc | 2 |
| 3 | 🪟 Gypsum | 4 |
| 4 | 🟧 Calcite | 8 |
| 5 | 🟪 Fluorite | 16 |
| 6 | 🦷 Apatite | 32 |
| 7 | 🧱 Feldspar | 64 |
| 8 | 🔮 Quartz | 128 |
| 9 | 🟡 Topaz | 256 |
| 10 | 🔴 Corundum | 512 |
| 11 | 💎 Diamond | 1024 |

#### Fusion

Stars fuse lighter nuclei into heavier ones only up to iron, where fusion stops releasing energy, so gold and uranium need rapid neutron capture, such as in the flood of neutrons when neutron stars collide. Like Fantasy, the web version draws each tile as a pixel-art sprite, and the terminal uses the emoji shown here.

| Rank | Tile | Points |
|---:|---|---:|
| 1 | ✨ Quark | Starting tile |
| 2 | 🔴 Proton | 2 |
| 3 | 💧 Hydrogen | 4 |
| 4 | 🎈 Helium | 8 |
| 5 | 💎 Carbon | 16 |
| 6 | 💨 Oxygen | 32 |
| 7 | 🏮 Neon | 64 |
| 8 | 💻 Silicon | 128 |
| 9 | 🔩 Iron | 256 |
| 10 | 🪙 Gold | 512 |
| 11 | 🟢 Uranium | 1024 |

#### Computing

Each layer is built from the ones below it, as in the Nand2Tetris course: transistors make gates, gates make adders and the ALU, and so on up through software to the Internet. Like Fantasy, the web version draws each tile as a pixel-art sprite, and the terminal uses the emoji shown here.

| Rank | Tile | Points |
|---:|---|---:|
| 1 | 🔌 Transistor | Starting tile |
| 2 | 🚪 Logic gate | 2 |
| 3 | 🧮 Adder | 4 |
| 4 | 🔣 ALU | 8 |
| 5 | 🧠 CPU | 16 |
| 6 | 🔢 Opcode | 32 |
| 7 | 📝 Assembly | 64 |
| 8 | 🏭 Compiler | 128 |
| 9 | 💻 OS | 256 |
| 10 | 📱 App | 512 |
| 11 | 🌐 Internet | 1024 |

#### Messages

The history of communication, in the order each way first appeared, from hand stencils on cave walls to the phone in your pocket. The web version shows when and where each one began under the tile list. Like Fantasy, the web version draws each tile as a pixel-art sprite, and the terminal uses the emoji shown here.

| Rank | Tile | Points |
|---:|---|---:|
| 1 | 🦬 Cave art | Starting tile |
| 2 | 🧱 Cuneiform | 2 |
| 3 | 🔤 Alphabet | 4 |
| 4 | 📜 Paper | 8 |
| 5 | 📰 Printing | 16 |
| 6 | 📨 Telegraph | 32 |
| 7 | 📞 Telephone | 64 |
| 8 | 📻 Radio | 128 |
| 9 | 📺 Television | 256 |
| 10 | 📡 Satellite | 512 |
| 11 | 📱 Smartphone | 1024 |

#### Botany

The tiles follow plant groups in the order they first appear in the fossil record, from green algae about a billion years ago to flowering plants about 135 million years ago. Mosses come late: their lineage is old, but soft plants fossilize poorly, and the oldest certain moss fossils are only about 330 million years old. The web version draws each tile as a pixel-art sprite and shows a fact about each one, and the terminal uses the emoji shown here.

| Rank | Tile | Points |
|---:|---|---:|
| 1 | 🌊 Algae | Starting tile |
| 2 | 🍀 Liverwort | 2 |
| 3 | 🪴 Clubmoss | 4 |
| 4 | 🌿 Fern | 8 |
| 5 | 🎋 Horsetail | 16 |
| 6 | 🌰 Seed fern | 32 |
| 7 | 🌱 Moss | 64 |
| 8 | 🌲 Conifer | 128 |
| 9 | 🌴 Cycad | 256 |
| 10 | 🍂 Ginkgo | 512 |
| 11 | 🌸 Flower | 1024 |

#### Fossils

The tiles follow prehistoric animals in the order they first appear in the fossil record, from trilobites about 521 million years ago, in the Cambrian, to the woolly mammoth about 400,000 years ago, in the Ice Age. Most tiles are a single genus, and a few are a group: sea scorpions, placoderms, ichthyosaurs and stegosaurs. The mammoth genus is about 5 million years old, older than Smilodon, so the top tile is the woolly mammoth. The web version draws each tile as a pixel-art sprite and shows a fact about each one, and the terminal uses the emoji shown here. The terminal's tiles shorten five long names, such as Anomalo. for Anomalocaris, and its panel and the web show them in full. Boards with 12 tiers add 🦂 Sea scorpion, the eurypterids, between Anomalocaris and Placoderm.

| Rank | Tile | Points |
|---:|---|---:|
| 1 | 🪲 Trilobite | Starting tile |
| 2 | 🦑 Anomalocaris | 2 |
| 3 | 🦈 Placoderm | 4 |
| 4 | 🐟 Tiktaalik | 8 |
| 5 | 🦎 Dimetrodon | 16 |
| 6 | 🐬 Ichthyosaur | 32 |
| 7 | 🦕 Stegosaur | 64 |
| 8 | 🪶 Archaeopteryx | 128 |
| 9 | 🦖 Tyrannosaurus | 256 |
| 10 | 🐅 Smilodon | 512 |
| 11 | 🦣 Mammoth | 1024 |

#### Hominins

The tiles follow our lineage and its relatives in the order they first appear in the fossil record, from Toumaï, the 7-million-year-old skull of *Sahelanthropus*, to *Homo sapiens*, about 300,000 years ago. Each tier is dated by the oldest fossils widely assigned to it, using the Smithsonian's Human Origins Program dates where it gives them. Denisovans and *Homo floresiensis* are left out, because their own fossils are younger than the oldest *Homo sapiens*, which has to stay on top. The web version draws each tile as a pixel-art sprite: the two oldest, known mostly from fragments, as their best-known fossils (Toumaï's skull and *Orrorin*'s thigh bone), and the rest as figures with something they're known for, from Lucy's stride and Nutcracker Man's grass stem to a hand axe and campfire, a Neanderthal's spear and a hand stencil. It also shows a fact about each one. The terminal uses the emoji shown here, and its tiles shorten long names, such as Australop. for Australopith, and its panel and the web show them in full. Boards with 12 tiers add *Kenyanthropus* (🪨, about 3.5 million years ago) between Australopith and Paranthropus: its only skull is too distorted to settle whether it's a genus of its own.

| Rank | Tile | Points |
|---:|---|---:|
| 1 | 💀 Toumaï | Starting tile |
| 2 | 🦴 Orrorin | 2 |
| 3 | 🌳 Ardipithecus | 4 |
| 4 | 👣 Australopith | 8 |
| 5 | 🥜 Paranthropus | 16 |
| 6 | 🔨 H. habilis | 32 |
| 7 | 🔥 H. erectus | 64 |
| 8 | 🧭 H. antecessor | 128 |
| 9 | 🦣 Neanderthal | 256 |
| 10 | ⭐ H. naledi | 512 |
| 11 | 🧍 H. sapiens | 1024 |

#### Dynasties

The tiles follow China's major dynasties in order, from the Shang, about 1600 BCE, to the Qing, which ended in 1912. The Xia, traditionally the first dynasty, is left out because archaeology hasn't confirmed it, and periods of division such as the Three Kingdoms fall between tiles. The web version draws each tile as a pixel-art sprite and shows a fact about each one, and the terminal uses the emoji shown here.

| Rank | Tile | Points |
|---:|---|---:|
| 1 | 🐢 Shang | Starting tile |
| 2 | 🔔 Zhou | 2 |
| 3 | 🧱 Qin | 4 |
| 4 | 🐫 Han | 8 |
| 5 | 📜 Jin | 16 |
| 6 | 🛶 Sui | 32 |
| 7 | 🐎 Tang | 64 |
| 8 | 🧭 Song | 128 |
| 9 | 🏹 Yuan | 256 |
| 10 | 🏺 Ming | 512 |
| 11 | 🐉 Qing | 1024 |

#### Phonemes

The tiles follow consonants by where in the mouth they're made, from the lips to the throat, one sound for each place. The web version draws each one as a pixel-art close-up of the mouth and throat, seen from the side and cut down the middle as in a phonetics textbook. A yellow burst marks the place of articulation, and the part that moves to it is orange. The web version also shows a fact about each one. The terminal uses the emoji shown here. Two names are shortened to fit the terminal's tiles: Lip-teeth is labiodental, and Post-ridge is postalveolar. Boards with 12 tiers add Epiglottal /ʜ/ between Pharyngeal and Glottal.

| Rank | Tile | Points |
|---:|---|---:|
| 1 | 👄 Bilabial /p/ | Starting tile |
| 2 | 🫦 Lip-teeth /f/ | 2 |
| 3 | 🦷 Dental /θ/ | 4 |
| 4 | 👅 Alveolar /t/ | 8 |
| 5 | 🤫 Post-ridge /ʃ/ | 16 |
| 6 | 🌀 Retroflex /ʈ/ | 32 |
| 7 | 🦴 Palatal /j/ | 64 |
| 8 | 👃 Velar /k/ | 128 |
| 9 | 🍇 Uvular /q/ | 256 |
| 10 | 🧣 Pharyngeal /ħ/ | 512 |
| 11 | 🎤 Glottal /ʔ/ | 1024 |

#### Databases

The tiles follow how we store data, from the punched cards that counted the 1890 US census, through the first database systems of the 1960s (GE's IDS, then IBM's IMS for Apollo), to IBM's System R, where SQL began. It then goes through the SQL databases that spread it: Oracle, Postgres, MySQL and SQLite. It ends with Google's Bigtable, MongoDB and Spanner, which spread data across thousands of machines and finally the whole planet. The web version draws each one as a pixel-art sprite of its era's hardware or a plain symbol of it, from a punched card and a Saturn V to a floppy disk, a rack of servers and a GPS satellite, and shows a fact about each one. The terminal uses the emoji shown here. Boards with 12 tiers add dBase between Oracle and Postgres.

| Rank | Tile | Points |
|---:|---|---:|
| 1 | 🎫 Punch card | Starting tile |
| 2 | 🔗 IDS | 2 |
| 3 | 🚀 IMS | 4 |
| 4 | 🔬 System R | 8 |
| 5 | 🔮 Oracle | 16 |
| 6 | 🐘 Postgres | 32 |
| 7 | 🐬 MySQL | 64 |
| 8 | 📱 SQLite | 128 |
| 9 | 🌍 Bigtable | 256 |
| 10 | 🍃 MongoDB | 512 |
| 11 | 🌐 Spanner | 1024 |

#### Indo-Euro

The tiles climb the Indo-European family tree, one language for each branch, from the most recently written down to the earliest attested, with reconstructed Proto-Indo-European, which no one ever wrote down, as the prize. Each language is dated by its earliest written evidence, its own text or its words in another language's: Indo-Aryan counts from its gods' names in a Mitanni treaty of about 1350 BCE, since the Rigveda was handed down orally, Greek from Linear B, and Hittite from names in Old Assyrian tablets of about 1900 BCE. The web version draws each tile as the object that holds that evidence, such as the purple-and-silver Gothic Bible, an Ogham stone, a Linear B tablet and a Kanesh tablet in its sealed clay envelope, with the asterisk of a reconstructed form for PIE, and shows a fact about each one. The terminal uses the emoji shown here. Slavonic is Old Church Slavonic, and Irish counts from Primitive Irish in Ogham. Boards with 12 tiers add Lithuanian (📖, first written about 1515) below Albanian.

| Rank | Tile | Written | Points |
|---:|---|---:|---:|
| 1 | 🦅 Albanian | 1462 | Starting tile |
| 2 | 🔤 Slavonic | 800s | 2 |
| 3 | 🐫 Tocharian | 500s | 4 |
| 4 | 🍇 Armenian | 400s | 8 |
| 5 | 🪨 Irish | 300s | 16 |
| 6 | 🪶 Gothic | 300s | 32 |
| 7 | 🐺 Latin | 560 BC | 64 |
| 8 | 🐎 Indo-Aryan | 1350 BC | 128 |
| 9 | 🏺 Greek | 1400 BC | 256 |
| 10 | 🧱 Hittite | 1900 BC | 512 |
| 11 | 🐑 PIE | never | 1024 |

#### Theories

The tiles climb through ideas about language in the order they were put forward: from Pāṇini's Sanskrit grammar, through the 19th-century discovery of the Indo-European family and its sound laws, to 20th-century structuralism, generative grammar, sociolinguistics and Optimality Theory. Each tier is dated by its founding work or event, so the order is strictly chronological. Linguistic relativity is dated by Sapir's 1929 essay, so its tile is Sapir. The web version draws each one as a pixel-art sprite of an object that stands for its key idea, from a lotus over a palm-leaf book tied with a thread for Pāṇini's sūtras and a family tree for the comparative method, to a syntax tree for generative grammar, a department store for Labov and a podium of ranked constraints for Optimality Theory, and shows a fact about each one. The terminal uses the emoji shown here. Boards with 12 tiers add Alexandria, the Alexandrian scholars of Homer, between Panini and Comparison.

| Rank | Tile | Points |
|---:|---|---:|
| 1 | 🪷 Panini | Starting tile |
| 2 | 🌳 Comparison | 2 |
| 3 | 🐺 Grimm | 4 |
| 4 | 📏 Neogrammar | 8 |
| 5 | 📄 Saussure | 16 |
| 6 | 🏰 Prague | 32 |
| 7 | 👓 Sapir | 64 |
| 8 | 🔬 Bloomfield | 128 |
| 9 | 🧠 Generative | 256 |
| 10 | 🏬 Labov | 512 |
| 11 | 👉 Optimality | 1024 |

#### Syntax

The tiles follow grammatical features of the world's languages, from the most common to the rarest, using the [World Atlas of Language Structures](https://wals.info) (WALS). You start with subject endings on verbs, found in about 62% of the languages WALS samples for them, and climb through evidentials, ergative case and noun classes to the rarest word orders. The top tile, object-subject-verb, is the dominant order in just 4 of the 1,376 languages WALS samples. The web version draws each tier as a small pixel-art diagram built from word blocks, a red rounded subject, a blue square object and a green arrow-shaped verb: a verb with a subject ending snapped on, an eye and an ear for evidentials, and the blocks stacked in each word order, read downward. The terminal uses the emoji shown here. Syntax has 11 tiers, so it's played only on the 4×4 board.

| Rank | Tile | Share of languages | Points |
|---:|---|---:|---:|
| 1 | 🧩 SubjAffix (subject affixes on the verb) | 62% | Starting tile |
| 2 | 💬 QParticle (yes/no question particle) | 60% | 2 |
| 3 | 👀 Evidential (marks how you know) | 57% | 4 |
| 4 | 🗾 SOV (subject-object-verb) | 41% | 8 |
| 5 | 🫂 Clusivity (inclusive and exclusive "we") | 32% | 16 |
| 6 | 🧊 Ergative (ergative-absolutive case) | 17% | 32 |
| 7 | 👤 NoProDrop (subject pronouns required) | 12% | 64 |
| 8 | 🦁 NounClass (five or more genders) | 9% | 128 |
| 9 | 🌴 VOS (verb-object-subject) | 1.8% | 256 |
| 10 | 🐆 OVS (object-verb-subject) | 0.8% | 512 |
| 11 | 💎 OSV (object-subject-verb) | 0.3% | 1024 |

New tiles are the first tile 90% of the time and the second 10% of the time (Atom or Cell in Scale).
#### Thinkers

The tiles climb through philosophers of the 19th and 20th centuries, from Hegel to Sartre, the line-up of a standard survey course, in order of birth. Wittgenstein and Heidegger were both born in 1889, but Wittgenstein came first, in April. The web version draws each one as a pixel-art portrait, built from features their portraits and photographs document, such as Marx's beard and Sartre's glasses and pipe, with a prop that echoes the tier's emoji, such as Hegel's owl. It also shows a fact about each one. The terminal uses the emoji shown here, and its tiles shorten three long names, such as Schopen. for Schopenhauer, and its panel and the web show them in full. Boards with 12 tiers add Mill between Schopenhauer and Kierkegaard: he belongs to neither of the course's lines of descent, from idealism to existentialism and from Frege to Wittgenstein.

| Rank | Tile | Born | Points |
|---:|---|---:|---:|
| 1 | 🦉 Hegel | 1770 | Starting tile |
| 2 | 🐩 Schopenhauer | 1788 | 2 |
| 3 | 🎭 Kierkegaard | 1813 | 4 |
| 4 | 🏭 Marx | 1818 | 8 |
| 5 | 🔨 Nietzsche | 1844 | 16 |
| 6 | ⭐ Frege | 1848 | 32 |
| 7 | 🔍 Husserl | 1859 | 64 |
| 8 | 💈 Russell | 1872 | 128 |
| 9 | 🪜 Wittgenstein | 1889 | 256 |
| 10 | 🌲 Heidegger | 1889 | 512 |
| 11 | 🚪 Sartre | 1905 | 1024 |

#### Greeks

The tiles climb through the Greek philosophers of a standard ancient philosophy survey course, from Thales to Epicurus, in order of birth. Dates before Socrates are estimates handed down from ancient chronographers. Zeno and Empedocles were born about the same time, so Zeno comes first, as Apollodorus put his prime twenty years earlier, and Democritus, though counted among the pre-Socratics, was born about nine years after Socrates. The web version draws each one as a pixel-art portrait with a prop that echoes the tier's emoji, such as Heraclitus's fire and Zeno's tortoise. Socrates, Plato, Aristotle and Epicurus follow their surviving busts, such as Socrates's bald head, snub nose and beard. No likeness of the earlier philosophers survives, so they're drawn as conventional bearded figures in Greek dress. It also shows a fact about each one. The terminal uses the emoji shown here, and its tiles shorten Anaximander to Anaximan., and its panel and the web show the name in full. Boards with 12 tiers add Empedocles between Zeno and Socrates: the course carries Democritus's answer to Parmenides, atoms and void, on to Epicurus.

| Rank | Tile | Born | Points |
|---:|---|---:|---:|
| 1 | 💧 Thales | c. 620 BC | Starting tile |
| 2 | 🐟 Anaximander | c. 610 BC | 2 |
| 3 | 📐 Pythagoras | c. 570 BC | 4 |
| 4 | 🔥 Heraclitus | c. 540 BC | 8 |
| 5 | 🌙 Parmenides | c. 515 BC | 16 |
| 6 | 🐢 Zeno | c. 490 BC | 32 |
| 7 | 🪰 Socrates | 469 BC | 64 |
| 8 | 😄 Democritus | c. 460 BC | 128 |
| 9 | 🏫 Plato | c. 428 BC | 256 |
| 10 | 🐙 Aristotle | 384 BC | 512 |
| 11 | 🏡 Epicurus | 341 BC | 1024 |
#### 1789

The tiles follow the French Revolution through the milestones a standard course covers, in order, from the Estates-General of May 1789 to Bonaparte's coup of 18 Brumaire in November 1799, where most histories end it. The web version draws each one as a pixel-art sprite of an emblem of its event, from the three estates' hats and the Bastille's tower to the guillotine, a lobster for Thermidor and a bicorne in fog, and shows a fact about each one. The terminal uses the emoji shown here. The terminal's tiles shorten three long names, such as Tennis. for the Tennis Court Oath, and its panel and the web show them in full. Boards with 12 tiers add the Women's March on Versailles (🥖, October 1789) between the Declaration of the Rights of Man and the flight to Varennes.

| Rank | Tile | Date | Points |
|---:|---|---:|---:|
| 1 | 🪶 Estates | May 1789 | Starting tile |
| 2 | 🎾 Tennis Oath | June 1789 | 2 |
| 3 | 🏰 Bastille | July 1789 | 4 |
| 4 | 📜 Rights of Man | August 1789 | 8 |
| 5 | 🐎 Varennes | June 1791 | 16 |
| 6 | 🐓 Republic | September 1792 | 32 |
| 7 | 👑 Regicide | January 1793 | 64 |
| 8 | 🔪 Terror | September 1793 | 128 |
| 9 | 🦞 Thermidor | July 1794 | 256 |
| 10 | 🎩 Directory | November 1795 | 512 |
| 11 | 🌁 Brumaire | November 1799 | 1024 |

#### Ciphers

The tiles follow ciphers in the order they appear in the record, from the letter swaps of the Hebrew Bible to the post-quantum standard NIST approved in 2024. The web version draws each one as a pixel-art sprite of its device or a symbol of it, from a scroll and a leather-wound staff to a chip and a lattice of points, and shows a fact about each one. The terminal uses the emoji shown here. The ancient dates are approximate. The cipher named for Vigenère was published by Giovan Battista Bellaso in 1553, and the 19th century credited the wrong man. The terminal's tiles shorten One-time pad to One-time. Boards with 12 tiers add the Spartan scytale between Atbash and Caesar: it's the least certain tier, since some historians doubt it ever hid a message.

| Rank | Tile | Year | Points |
|---:|---|---:|---:|
| 1 | 📜 Atbash | c. 600 BC | Starting tile |
| 2 | 🦅 Caesar | c. 50 BC | 2 |
| 3 | 📊 al-Kindi | 800s | 4 |
| 4 | 🧭 Alberti | 1467 | 8 |
| 5 | 🔑 Vigenère | 1553 | 16 |
| 6 | 📓 One-time pad | 1882 | 32 |
| 7 | 💡 Enigma | 1918 | 64 |
| 8 | 🧱 DES | 1975 | 128 |
| 9 | 🔐 RSA | 1977 | 256 |
| 10 | 🔒 AES | 2001 | 512 |
| 11 | 💠 ML-KEM | 2024 | 1024 |

#### Empires

The tiles grow through empires from around the world, in order of their largest land area as the political scientist Rein Taagepera estimated it from historical atlases, from Akkad to the British Empire. These are rough estimates, and others measure some empires larger or smaller. Qing and Han are left out because Dynasties has them. The web version draws each one as a pixel-art sprite of an object or building it's known for, such as Mali's mud-brick mosque in Timbuktu or the Inca's knotted quipu, and shows a fact about each one. The terminal uses the emoji shown here. Boards with 12 tiers add Assyria between Mali and the Inca: Akkad already stands for Mesopotamia.

| Rank | Tile | Largest area | Points |
|---:|---|---:|---:|
| 1 | 👑 Akkadian (2250 BC) | 0.65 million km² | Starting tile |
| 2 | 🪙 Mali (1380) | 1.1 million km² | 2 |
| 3 | 🦙 Inca (1527) | 2.0 million km² | 4 |
| 4 | 🐘 Mughal (1690) | 4.0 million km² | 8 |
| 5 | 🦅 Roman (AD 117) | 5.0 million km² | 16 |
| 6 | 🐎 Achaemenid (500 BC) | 5.5 million km² | 32 |
| 7 | 🕌 Umayyad (AD 720) | 11.1 million km² | 64 |
| 8 | 🚢 Spanish (1810) | 13.7 million km² | 128 |
| 9 | 🚂 Russian (1895) | 22.8 million km² | 256 |
| 10 | 🏹 Mongol (1270) | 24.0 million km² | 512 |
| 11 | 🌍 British (1920) | 35.5 million km² | 1024 |

#### Sci-Fi

The science-fiction counterpart to Fantasy: a starship's crew, from the newest Cadet to the Captain. They're generic roles of the genre, not any one story's characters or uniforms. Each fact is real history: where the word came from, such as Karel Čapek's 1920 play that introduced the word robot, or a real person who did the job. Like Fantasy, the web version draws each crew member as a pixel-art sprite, and the terminal uses the emoji shown here. Boards with 12 tiers add the Mechanic between Cadet and Medic, since the Engineer covers much the same work.

| Rank | Tile | Points |
|---:|---|---:|
| 1 | 🔰 Cadet | Starting tile |
| 2 | 🩺 Medic | 2 |
| 3 | 🪖 Marine | 4 |
| 4 | 🚀 Pilot | 8 |
| 5 | 🧪 Scientist | 16 |
| 6 | 🔩 Engineer | 32 |
| 7 | 🧭 Navigator | 64 |
| 8 | 🤖 Robot | 128 |
| 9 | 🦾 Android | 256 |
| 10 | 🏅 Commander | 512 |
| 11 | 🌟 Captain | 1024 |

#### Sages

The tiles climb through the Chinese philosophers of a standard Chinese philosophy survey course, from Laozi to Wang Yangming, in order of birth. Laozi comes first by the tradition of Sima Qian's *Records of the Grand Historian*, which makes him an older contemporary of Confucius, though some scholars doubt he lived at all, and dates before the Han are estimates. The web version draws each one as a pixel-art portrait with a prop that echoes the tier's emoji, such as Laozi's ox and Zhuangzi's butterfly. No likeness of any of them survives, so they follow the conventional figures of later paintings, such as Confucius in a scholar's robe and cap, in the dress of each one's period. It also shows a fact about each one. The terminal's tiles shorten Dong Zhongshu to Dong Zh. and Wang Yangming to Wang Yang., and its panel and the web show the names in full. Boards with 12 tiers add Yang Zhu between Mozi and Mencius: no book of his survives, and he's known mostly through Mencius's attacks on him.

| Rank | Tile | Born | Points |
|---:|---|---:|---:|
| 1 | 🐂 Laozi | 6th c. BC (traditional) | Starting tile |
| 2 | 🎵 Confucius | 551 BC | 2 |
| 3 | 🏯 Mozi | c. 470 BC | 4 |
| 4 | 🌱 Mencius | c. 372 BC | 8 |
| 5 | 🦋 Zhuangzi | c. 369 BC | 16 |
| 6 | 🪵 Xunzi | c. 310 BC | 32 |
| 7 | 🐇 Han Feizi | c. 280 BC | 64 |
| 8 | 🌗 Dong Zhongshu | c. 179 BC | 128 |
| 9 | 🌑 Wang Bi | AD 226 | 256 |
| 10 | 📖 Zhu Xi | 1130 | 512 |
| 11 | 🎍 Wang Yangming | 1472 | 1024 |

#### Indian

The tiles climb through the Indian philosophers of a standard survey course, from Yajnavalkya to Ramanuja, across the schools: Vedanta, Samkhya, Jain, Carvaka, Buddhist, Vaisheshika, Nyaya and Yoga. Most of their dates are uncertain by centuries, so the order follows the usual estimates. Kapila, Samkhya's founder, is known only from legend and is put before the Buddha, as tradition has it. Ajita, a materialist, comes before the Buddha because the Pali canon counts him among the elder teachers of the Buddha's day. Kanada's sutra is usually put about 100 BC, and Gautama's and Patanjali's in the first centuries AD, before Nagarjuna. No likeness of any of them survives, so the web version draws each one as a pixel-art figure in the dress and iconography of their tradition, such as the Buddha's ushnisha and long earlobes, Shankara's saffron robe and staff, and the namam on Ramanuja's brow, with a prop for their story or teaching, such as Yajnavalkya's gold-horned cow and Nagarjuna's empty circle. It also shows a fact about each one. The terminal's tiles shorten Yajnavalkya to Yajnaval., and its panel and the web show the name in full. Boards with 12 tiers add Patanjali between Gautama and Nagarjuna: his Yoga shares the metaphysics of Samkhya, which Kapila stands for.

| Rank | Tile | Dated | Points |
|---:|---|---:|---:|
| 1 | 🐄 Yajnavalkya | c. 700 BC | Starting tile |
| 2 | 🔢 Kapila | legend | 2 |
| 3 | 🐜 Mahavira | 6th c. BC | 4 |
| 4 | 🧶 Ajita | 5th c. BC | 8 |
| 5 | 🪷 Buddha | 5th c. BC | 16 |
| 6 | 🌾 Kanada | c. 100 BC | 32 |
| 7 | 🔍 Gautama | c. 100–200 | 64 |
| 8 | 🐍 Nagarjuna | c. 150–250 | 128 |
| 9 | 💭 Vasubandhu | 4th c. | 256 |
| 10 | 🧭 Shankara | 8th c. | 512 |
| 11 | 🙏 Ramanuja | 11th–12th c. | 1024 |

#### Logic

The tiles climb through the history of logic, told by its systems and ideas rather than its logicians: from Aristotle's syllogism through Stoic and medieval logic, Leibniz, Boole and Frege, to the paradox that shook the foundations of mathematics, Gödel's incompleteness and Turing's machine. The Turing machine is the top tile because it settled Hilbert's decision problem, the heir of Leibniz's dream of deciding any question by calculation. The web version draws each one as a pixel-art object that stands for it, such as a Stoa column for Stoic logic, a turned A in a stone block for the quantifier, a snake swallowing its tail for the paradox and a jigsaw missing a piece for incompleteness, and shows a fact about each one. The terminal uses the emoji shown here. Its tiles shorten three names, such as Supposit. for Supposition, and its panel and the web show them in full. Boards with 12 tiers add modal logic (🎲, from 1912) between Principia and Incomplete, since it branches off the line from Aristotle to Turing.

| Rank | Tile | Date | Points |
|---:|---|---:|---:|
| 1 | 📜 Syllogism | c. 350 BC | Starting tile |
| 2 | 🔗 Stoic logic | c. 250 BC | 2 |
| 3 | 💬 Supposition | 1200s | 4 |
| 4 | 🧮 Calculemus | 1679 | 8 |
| 5 | 💡 Boolean | 1847 | 16 |
| 6 | 🌐 Quantifier | 1879 | 32 |
| 7 | 🪜 Peano axioms | 1889 | 64 |
| 8 | 💈 Paradox | 1901 | 128 |
| 9 | 📚 Principia | 1910 | 256 |
| 10 | 🧩 Incomplete | 1931 | 512 |
| 11 | 💻 Computable | 1936 | 1024 |

#### Tales

The tiles follow landmark works of fantasy in the order they were published, from the Old English Beowulf to Harry Potter, by way of China, France, the Arab world and Germany. The web version draws each one as a pixel-art sprite of a motif from the work or its tradition, from a dragon over its hoard and the sword in the stone to a round green door, a plain gold ring and an owl with a letter, and shows a fact about each one. The terminal uses the emoji shown here. Some years are those of a famous edition rather than the first telling: Beowulf's is its only manuscript, Journey to the West's is its oldest surviving printing, and the Arabian Nights' is Antoine Galland's French translation, which brought the tales to Europe. The tiles call Journey to the West by its Chinese title, Xiyouji, shorten Madame d'Aulnoy's Les Contes des Fées to Les Contes, and name The Lord of the Rings by its first volume, The Fellowship of the Ring. The terminal's tiles also shorten Morte Darthur to Morte. and Harry Potter to Harry P. Boards with 12 tiers add Robert E. Howard's Conan between Alice and The Hobbit: pulp stories are the most niche of the twelve.

| Rank | Tile | Published | Points |
|---:|---|---:|---:|
| 1 | 🐉 Beowulf | c. 1000 | Starting tile |
| 2 | 🏰 Morte Darthur | 1485 | 2 |
| 3 | 🐒 Xiyouji | 1592 | 4 |
| 4 | 🧚 Les Contes | 1697 | 8 |
| 5 | 🪔 Nights | 1704 | 16 |
| 6 | 🐺 Grimm | 1812 | 32 |
| 7 | 🐇 Alice | 1865 | 64 |
| 8 | 💍 The Hobbit | 1937 | 128 |
| 9 | 🌋 Fellowship | 1954 | 256 |
| 10 | 🌊 Earthsea | 1968 | 512 |
| 11 | 🪄 Harry Potter | 1997 | 1024 |

#### Falsafa

*Falsafa* is Arabic for philosophy, and the tiles climb through philosophy written in Arabic in the Islamic world, from al-Kindi in 9th-century Baghdad to Mulla Sadra in Safavid Iran, the line-up of a standard course, in order of birth. Not all of them were Arabs: al-Razi, Ibn Sina, al-Ghazali, Suhrawardi and Mulla Sadra were Persian, Maimonides was Jewish and wrote his Arabic in Hebrew letters, and several were born in al-Andalus or North Africa. What they share is the language of their major works. Al-Ghazali and Ibn Khaldun criticized the *falasifa*, but a course on the tradition covers both. The web version draws each one as a pixel-art portrait. No authentic portrait of any of them survives, so each is a conventional scholar in the dress of his time, and a prop carries who he is, such as al-Farabi's oud, Ibn Tufayl's gazelle and Mulla Sadra's spiral for substantial motion. It also shows a fact about each one. The terminal uses the emoji shown here, and its tiles shorten Ibn Khaldun and Mulla Sadra, and its panel and the web show them in full. Boards with 12 tiers add al-Razi between al-Kindi and al-Farabi: most of his philosophy is lost, and he stands outside the line from al-Kindi to Ibn Rushd that the course follows.

| Rank | Tile | Born | Points |
|---:|---|---:|---:|
| 1 | 🔦 al-Kindi | c. 800 | Starting tile |
| 2 | 🎵 al-Farabi | c. 870 | 2 |
| 3 | 💊 Ibn Sina | c. 970 | 4 |
| 4 | 🔥 al-Ghazali | 1058 | 8 |
| 5 | 🦌 Ibn Tufayl | c. 1116 | 16 |
| 6 | 📜 Ibn Rushd | 1126 | 32 |
| 7 | 🧭 Maimonides | 1138 | 64 |
| 8 | 🌅 Suhrawardi | c. 1154 | 128 |
| 9 | 🕋 Ibn Arabi | 1165 | 256 |
| 10 | 👑 Ibn Khaldun | 1332 | 512 |
| 11 | 🌀 Mulla Sadra | c. 1571 | 1024 |

#### Futures

The tiles follow landmark works of science fiction in the order they were first published, from Lucian's voyage to the Moon in the 2nd century to Liu Cixin's The Three-Body Problem, written in Greek, Latin, English, French, Russian, Polish and Chinese. The web version draws each one as a pixel-art sprite of a motif from its story, from Lucian's ship carried up on a whirlwind and a stitched hand to a giant worm in the dunes and three suns, and shows a fact about each one. The sprites follow the texts, never a film or cover. The terminal uses the emoji shown here, and its tiles shorten the longer titles, such as Frankenstein to Frankenst., and its panel and the web show them in full. Boards with 12 tiers add Kepler's Somnium (🔭, 1634) between True History and The Blazing World: Lucian already makes the trip to the Moon.

| Rank | Tile | Published | Points |
|---:|---|---:|---:|
| 1 | 🌙 True History | 2nd c. | Starting tile |
| 2 | 🔥 Blazing World | 1666 | 2 |
| 3 | 🧟 Frankenstein | 1818 | 4 |
| 4 | 🦑 20000 Leagues | 1869 | 8 |
| 5 | 🕐 Time Machine | 1895 | 16 |
| 6 | 🔢 We | 1924 | 32 |
| 7 | 🌌 Foundation | 1942 | 64 |
| 8 | 🌊 Solaris | 1961 | 128 |
| 9 | 🐛 Dune | 1963 | 256 |
| 10 | 💾 Neuromancer | 1984 | 512 |
| 11 | 🌞 Three-Body | 2006 | 1024 |

### Good to know

- **Best score:** the terminal version saves your best score in `~/.stardust_best` (or `~/.stardust_best_<board>` for other boards and Tetris, such as `~/.stardust_best_tetris`), and the web version saves it in your browser. The two aren't linked. Either way, one best score is shared across all themes.
- **Theme:** the terminal version remembers your theme in `~/.stardust_theme`, and the web version remembers it in your browser.
- **Theme tree:** the terminal version saves your stardust and unlocked themes in `~/.stardust_unlocks`, and the web version saves them in your browser. The two aren't linked.
- **Saved game:** the web version saves the game in progress in your browser, so it's still there after a refresh. The terminal version doesn't save games, so quitting ends the current one.
- **Terminal size:** the full layout, with a side panel listing every tile, needs 71x24. Narrower terminals such as phones get a compact layout that needs 46x25.
- **Repeatable games:** in the terminal, `stardust --seed 7` (or `cargo run --release -- --seed 7`) gives the same tile placements each time if you make the same moves.

## Development

See [Backend development](BACKEND.md) for the optional Pages Functions server, D1 migrations and tests.

```sh
cargo fmt                                  # Format
cargo test                                 # Run the unit tests
cargo clippy --all-targets -- -D warnings  # Lint
```

[CI](.github/workflows/ci.yml) checks formatting, runs the tests on Ubuntu and macOS, and builds the web version, for every pull request and every push to `main`.

The live site is deployed from `main` on Cloudflare Pages, so merging a pull request updates https://stardust.jklafka.cloud. [AGENTS.md](AGENTS.md) has the details.

The repo is a Cargo workspace, with the game rules shared by both versions:

| Path | Responsibility |
|---|---|
| `core/src/lib.rs` | Rules, tiles, themes, scoring and spawning, shared by both versions |
| `core/src/tetris.rs` | Tetris's rules, themed by the same tiers |
| `core/src/tree.rs` | The theme tree: costs, unlocking and earning stardust |
| `terminal/src/input.rs` | Key and mouse parsing, and swipe detection |
| `terminal/src/screen.rs` | Cell buffer that redraws only changed rows |
| `terminal/src/app.rs` | Layouts, drawing, animation and the main loop |
| `terminal/src/terminal.rs` | Raw mode, terminal size, input and signals |
| `terminal/src/best.rs` | Loading and saving the best score |
| `terminal/src/theme.rs` | Loading and saving the chosen theme |
| `terminal/src/unlocks.rs` | Loading and saving the theme tree's unlocks and stardust |
| `terminal/src/main.rs` | Argument parsing and startup |
| `web/src/lib.rs` | Functions exported to the page from WebAssembly |
| `web/src/sprites/` | Pixel art for the themes drawn with sprites |
| `web/src/labels/` | Text labels, such as dates, for the themes drawn with labels |
| `web/www/app.js` | Page logic: rendering, animation, keys, swipes, saved game, best score, theme and theme tree |
| `web/www/tetris.js` | Tetris on the page: drawing the well, keys and touch gestures |
| `terminal/src/app/well.rs` | Tetris in the terminal: its layouts, drawing and keys |
| `web/index.template.html`, `web/www/style.css` | The page itself, including the theme colors |
| `web/www/404.html` | The page shown for unknown addresses |
| `web/build.sh` | Compiles the game and generates `web/www/stardust.wasm` and `web/www/index.html` |

The terminal uses `libc`. The browser game has no JavaScript dependencies. The optional Pages backend uses `oauth4webapi` for Google sign-in.

Contributors and coding agents should also read [AGENTS.md](AGENTS.md), which covers the rules to preserve, how to test in a real terminal, and the Git workflow.
