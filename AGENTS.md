# AGENTS.md

Stardust is a game written in Rust: tiles slide on a 4x4 or bigger grid, and two matching tiles merge into the next tier, from the lowest tier up to the top one (Atom to Universe, or Bard to Wizard in the Fantasy theme). It has a terminal version for Unix, which uses `termios` through `libc`, and a web version that compiles the same rules to WebAssembly. The web version is live at https://stardust.jklafka.cloud.

## Commands

```sh
cargo run --release                       # Play in the terminal
cargo fmt                                 # Format
cargo test                                # Run all tests
cargo clippy --all-targets -- -D warnings # Lint
./web/build.sh                            # Build the web version into web/www
python3 -m http.server -d web/www 8000    # Serve it at http://localhost:8000
```

`web/build.sh` needs rustup with the `wasm32-unknown-unknown` target. Homebrew's `rust` formula can't compile to WebAssembly.

## Code layout

| File | Responsibility |
|---|---|
| `core/src/lib.rs` | Rules, tiers, themes, scoring, spawning. No terminal or web code. |
| `core/src/facts/` | Each theme's tier facts, one file per theme. |
| `core/src/tetris.rs` | Tetris's rules, driven by `tick(ms)` so they never read a clock. |
| `core/src/tree.rs` | The theme tree (`TREE`): costs, requirements, unlocking, earning stardust, and the unlocks' text format. |
| `terminal/src/input.rs` | Turns raw bytes into events and drags into swipes. |
| `terminal/src/screen.rs` | Cell buffer that redraws only changed rows. |
| `terminal/src/app.rs` | Layouts, drawing, animation, main loop. |
| `terminal/src/app/well.rs` | Tetris in the terminal: its layouts, drawing and input, as more of `App`. |
| `terminal/src/terminal.rs` | All `libc` and `unsafe` code: raw mode, size, input, signals. |
| `terminal/src/best.rs` | Loads and saves the best score. |
| `terminal/src/theme.rs` | Loads and saves the chosen theme in `~/.stardust_theme`. |
| `terminal/src/unlocks.rs` | Loads and saves the theme tree's unlocks and stardust in `~/.stardust_unlocks`. |
| `terminal/src/board.rs` | Loads and saves the chosen board (mode) in `~/.stardust_board`. |
| `terminal/src/main.rs` | Argument parsing and startup. |
| `web/src/lib.rs` | Plain functions exported from WebAssembly to the page. |
| `web/src/colors.rs` | Test only: checks every page color scheme in `web/www/style.css` for complete tokens and readable contrast. |
| `web/src/sprites/` | Pixel art for the themes drawn with sprites, one file per theme, drawn only by the web version. `mod.rs` lists which themes have sprites. |
| `web/src/labels/` | Short text labels, such as IPA symbols, for the themes drawn with labels, drawn only by the web version. `mod.rs` lists which themes have labels. |
| `web/www/app.js` | Page logic: rendering, animation, keys, swipes, saved game, best score, theme and theme tree. |
| `web/www/tetris.js` | Tetris on the page: canvas drawing, key repeat, touch gestures and the frame loop. `app.js` loads it with the release's `?v=`. |
| `web/www/style.css`, `web/index.template.html` | The page itself, including the theme palettes. Edit the template, not the generated `web/www/index.html`. |
| `web/www/manifest.webmanifest` | Lets players add the game to a home screen, where it opens without browser bars. |
| `web/www/404.html` | The page served for unknown paths. Standalone, with its own styles. |
| `web/build.sh` | Compiles the game and generates `web/www/stardust.wasm` and `web/www/index.html`, both gitignored. |

Keep game rules in `core` so both versions share them and they can be tested without a terminal or browser, and keep `unsafe` in `terminal/src/terminal.rs`. Tests live in a `#[cfg(test)]` module in the file they cover.

`web/src/lib.rs` and `web/www/app.js` are two sides of one interface, including the packed integers for moves, so change them together. Nothing type-checks that interface, and `cargo test` doesn't run the page.

## Rules to preserve

**Game**
- Each tile merges at most once per move.
- Top-tier tiles never merge, and adjacent ones don't count as an available move.
- The game ends only when the grid is full and no neighbors can merge.
- Board size, blocked cells, tiles spawned per move and the top rank belong to a mode (`Mode` and `MODES` in `core`), never to a theme. Blocked cells stop slides like the board's edge, never hold a tile, are placed at random each game, and never cut open cells off from each other.
- A blocked move changes nothing and spawns no tile.
- Making the top tile shows a win message, and the player can keep playing.

**Themes**
- Themes change only names, glyphs, colors, facts and the win message, never the rules.
- A theme has 12 tiers, or 11. On boards with an 11-tier mode, a 12-tier theme skips its `extra_tier`, so the 4x4 board keeps the tiers it had before. The extra tier is never the top one, so the win message suits every board. An 11-tier theme has no extra tier (`None`) and fits only 11-tier boards (`Theme::fits`): it can't be chosen on other boards, and changing to one, or loading a saved theme with a board it doesn't fit, falls back to the first theme, which must fit every board. Tetris climbs all 12 tiers, so it takes only 12-tier themes (`tetris::theme_fits`). Tile colors on the web (`--tile-N` in `style.css`) follow the theme's tier, not the rank.
- Each theme has one fact per tier (`Theme::facts`), which the web version shows under the tier list. A fact is a full paragraph in a literary tone, at most `MAX_FACT_CHARS`, and still true: check every claim against a reliable source. Facts live in `core/src/facts/<theme id>.rs`, with `-` in the id written as `_`, one entry per tier in tier order. Don't open a fact with the tier's name, because the page shows the name in front of it.
- Switching is allowed only before the first move, while the win message shows, or when the game is over (`Game::can_switch_theme`). Boards follow the same rule (`Game::can_switch_mode`), and changing board starts a new game.
- Unlocking a theme in the theme tree follows the same rule (`Game::can_unlock` and `Tetris::can_unlock`), so players unlock through `Game::unlock` or `Tetris::unlock`, never `Unlocks::unlock` directly. The tree can still be opened mid-game, and an affordable theme there says it can be unlocked when the game ends.
- Every glyph must meet the `char_width` rule.
- A tier's `name` (at most `MAX_NAME_LEN` bytes) fits the terminal's tiles. A name too long for them is shortened with a full stop where the word divides, using `abbreviated_tier`, and `full_name` keeps the whole name (at most `MAX_FULL_NAME_CHARS`). The web page and the terminal's wide panel show the full name, and web tiles fall back to the short name when the full one is wider than the tile. Other tiers use `tier`, which sets both to the same name.
- Adding a theme needs a CSS palette in `web/www/style.css` too, and a node in `TREE` in `core/src/tree.rs`: one line with its id, branch, cost and the nodes it requires, after them. Tests check that every theme is in the tree once.

**Theme tree**
- Only the root (Scale, the default) is unlocked at first, for new and existing players. A saved theme that's locked falls back to it.
- Merges earn stardust (`dust_for_move`), which adds up across games and boards. Unlocking spends it, needs every required node unlocked, and is allowed at any time. Choosing a theme still follows `Game::can_switch_theme`.
- `Game::theme_available` is the one place that decides whether a theme can be chosen: unlocked and fitting the board. Both versions use it.
- Unlocks are kept by theme id, so a node stays unlocked when what it requires changes.
- Retiring a node means one line in `RETIRED` in `core/src/tree.rs`, with the id and cost it had: players who unlocked it get the cost back when their unlocks load, and both versions save again at once, which drops the id, so the refund happens once.
- Saves: the web's `localStorage` key `stardust-unlocks` holds versioned JSON (`{"v":1,"dust":N,"unlocked":[ids]}`), and the terminal's `~/.stardust_unlocks` holds `Unlocks::to_text`. Other unknown ids are skipped, an invalid save starts fresh (only the root, no stardust), and save failures never interrupt the game.
- Themes drawn with sprites are listed in `web/src/sprites/mod.rs`, and each has its own file there. Sprites stay 16x24 with at most 15 colors plus transparency, like SNES sprites, and in tier order. Tests check all of this. Their tiers still need a glyph, because the terminal's tiles are too small to draw sprites.
- Themes drawn with text labels are listed in `web/src/labels/mod.rs`, one label per tier in tier order, each short (at most `MAX_CHARS`) and unique within its theme. A theme uses sprites or labels, never both. Each theme with labels sets its font stack in `--label-font` in `style.css`. Their tiers still need a glyph for the terminal.

**Tetris**
- Tetris is a mode after the merge boards, with id `tetris`: the web exports and `terminal/src/board.rs` number it `MODES.len()`, so its best score is `stardust-best-tetris` on the web and `~/.stardust_best_tetris` in the terminal. It isn't in `MODES`, because none of a `Mode`'s fields fit it.
- Themes skin it without changing its rules. Each piece is drawn as a fixed tier (`PIECE_TIERS`, never the top one), and level N stands for tier N, so level 12 shows the win message. Only themes with 12 tiers fit it (`tetris::theme_fits`), and switching to Tetris with one that doesn't falls back to the default theme. A test checks that the piece tiers have clearly different colors in every theme, so a new theme must pass it too.
- Pieces don't fall until the first action, so themes and boards can change until then, as before a merge game's first move.
- Gravity is capped at level 8 (`GRAVITY_MS`) to keep motion calm. Pieces move a whole cell at a time, and cleared rows disappear at once, with no flash.
- The page pauses a game when it's hidden or loses focus.
- In the terminal, the main loop wakes every `well::TICK_MS` while pieces fall, and otherwise waits as before. Held keys repeat at the system's key-repeat rate, since a terminal can't report key releases.

**Best score**
- Each mode keeps its own best score. `~/.stardust_best` holds the first mode's (4x4) as a plain integer, and other modes use `~/.stardust_best_<mode id>`. Keep that format so existing scores still load. On the web, the first mode's key is `stardust-best` and others add `-<mode id>`.
- Save failures must never interrupt the game.

**Terminal**
- While the game is running, write output through `terminal::write_out`, not `print!` or `println!`.
- `RawTerminal` must restore the terminal on every exit path, including signals and panics. Signal handlers only store to an atomic.
- Ctrl-C arrives as a key because `ISIG` is off, and Ctrl-Z deliberately does nothing.
- Keep `select` for waiting on input. See the comment on `input_ready`.

**Drawing**
- `char_width` only knows the characters the game draws. When adding an emoji, add it there if it isn't already covered, and use a single code point that is always double width, with no variation selector.
- The wide layout must fit a default 80x24 terminal, and the compact layout is for narrow terminals such as phones. Sizes are the `WIDE` and `COMPACT` constants in `terminal/src/app.rs`, and `LAYOUTS` there has a wide and a compact layout for each board size, all taking the same space. Tiles under 5 rows show only the rank and glyph.

**Input and animation**
- Queued input skips animation, so fast play never lags.
- Keep motion calm. The maintainer finds fast or scaling animation uncomfortable, so use no scale, bounce or flash. Slides take about 200ms in both versions, because the maintainer found 300ms sluggish, and merged tiles appear instantly when the slide ends. On the web, the end of a game fades in after the last move, and the board grays only slightly.

**Web**
- Tiles must stay square at every screen size, including phones. Their width and height use the same formula so content can't stretch them.
- The page uses no build step and no JavaScript dependencies. It loads the module with plain `WebAssembly.instantiate`.
- `localStorage` can be blocked, so best-score failures must never interrupt the game.
- Unlocking a theme opens a celebration dialog with a soft chime synthesized with the Web Audio API (no audio files). Sound is on by default, and the switch in the Colors dialog (and on the celebration) saves "off" in `localStorage` key `stardust-sound`. Audio and storage failures must be silent. Its sparkles only fade and drift, and are left out when the player prefers reduced motion.
- Page color schemes (Colors, `data-colors` on `<html>`) color only the page around the board, never the tiles, so they can change at any time. Each scheme sets every token in its `style.css` block and must pass the contrast test in `web/src/colors.rs`. When adding one, add it to that test's `SCHEMES` and to `COLOR_SCHEMES` in `app.js`. Auto (no attribute) follows the device, and its light block must stay a copy of Catppuccin Latte's.
- The choice is saved in `localStorage` key `stardust-colors`, and a small inline script in the template's head applies it before the page draws. Keep that script tiny and safe when storage fails.
- Saved games in `localStorage` key `stardust-game` belong to real players. A format change must keep loading older versions (currently v3, which added the mode and blocked cells and still accepts v1 and v2 as 4x4 games), and an invalid save must start a fresh game rather than crash. Tetris games aren't saved mid-play: the save is just `{ v: 3, mode: "tetris" }`, so a reload returns to Tetris.

## Dependencies

The terminal uses `libc`. Pages Functions use `oauth4webapi` for Google sign-in. Run `npm ci --ignore-scripts` and `node --test tests/backend.mjs` for backend changes. Ask the maintainer before adding a crate or a JavaScript package.

## Checking changes in a terminal

Unit tests don't cover drawing or terminal handling, so run the game for those changes. This uses tmux with a temporary `HOME`, which keeps tests from overwriting the player's real best score:

```sh
cargo build --release
tmux -L stardust-test -f /dev/null new-session -d -x 80 -y 24 -s game \
  "env HOME=$(mktemp -d) LANG=en_US.UTF-8 $PWD/target/release/stardust --seed 7"
tmux -L stardust-test send-keys -t game Left   # Send a key
tmux -L stardust-test capture-pane -pt game    # Show the screen (add -e for colors)
tmux -L stardust-test kill-server
```

Also check the compact layout with `-x 46 -y 25`. tmux can't show how colors, emoji and animation actually look, so say so in the PR when a change depends on them.

## Checking changes in a browser

Run web changes in a real browser, at a desktop size and a phone size, and try both keys and touch. To check an animation, sample positions frame by frame: timing and end states can look right when a tile actually jumps. Chrome's device emulation is useful, but it isn't the same as a real phone, so say so in the PR if you haven't used one.

## Deployment

The web version is live at https://stardust.jklafka.cloud. It's a Cloudflare Pages project named `stardust` (`stardust-dww.pages.dev`), connected to this repo. Every merge to `main` redeploys automatically, so merging ships to players. Each pull request gets a Cloudflare preview at `<branch>.stardust-dww.pages.dev`.

- Build output directory: `web/www`
- Caching: the custom domain lets browsers cache `.js` and `.css` for 4 hours, but not HTML or `.wasm`, and `*.pages.dev` doesn't show this. `web/build.sh` stamps a `?v=` release hash into the asset links so a browser can't mix old code with a new game file. Every asset the page loads must keep carrying that version.
- Build command: `curl -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal --target wasm32-unknown-unknown && . "$HOME/.cargo/env" && ./web/build.sh`
- Build settings live in the Cloudflare dashboard, not in this repo.
- `web/www/404.html` is served for unknown paths, so its links must be root-absolute (such as `/`).

## Git workflow

GitHub Actions (`.github/workflows/ci.yml`) runs `cargo fmt --check`, `cargo test` on Ubuntu and macOS, and the web build, on every PR and every push to `main`. It doesn't run clippy or test the page in a browser, and `main` has no branch protection, so GitHub won't block a merge on its own. Never push directly to `main`.

1. Work on a branch.
2. Before opening a PR, make sure `cargo fmt --check`, `cargo test` and `cargo clippy --all-targets -- -D warnings` pass. For drawing, terminal or web changes, also do the matching check above.
3. Open a PR that explains what changed, what was tested, and what wasn't.
4. Wait for CI (`gh pr checks --watch`). Once it passes, you may merge without further sign-off: `gh pr merge --squash --delete-branch`

Commit `Cargo.lock`. Keep plans and feature ideas in GitHub Issues, not in this file.
