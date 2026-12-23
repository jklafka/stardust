# AGENTS.md

Stardust is a game written in Rust: tiles slide on a 4x4 or bigger grid, and two matching tiles merge into the next tier, from the lowest tier up to the top one (Atom to Universe, or Bard to Wizard in the Fantasy theme). The rules compile to WebAssembly and are played on a web page, live at https://stardust.jklafka.cloud.

## Commands

```sh
cargo fmt                                 # Format
cargo test                                # Run all tests
cargo clippy --all-targets -- -D warnings # Lint
./web/build.sh                            # Build the page into web/www
python3 -m http.server -d web/www 8000    # Serve it at http://localhost:8000
```

`web/build.sh` needs rustup with the `wasm32-unknown-unknown` target. Homebrew's `rust` formula can't compile to WebAssembly.

## Code layout

| File | Responsibility |
|---|---|
| `core/src/lib.rs` | Rules, tiers, themes, scoring, spawning. No web code. |
| `core/src/facts/` | Each theme's tier facts, one file per theme. `mod.rs` lists them by theme id. Not part of `Theme`, so they stay out of the game's WebAssembly file. |
| `core/src/tetris.rs` | Tetris's rules, driven by `tick(ms)` so they never read a clock. |
| `core/src/tree.rs` | The theme tree (`TREE`): costs, requirements, unlocking and earning stardust. |
| `web/src/lib.rs` | Plain functions exported from WebAssembly to the page. |
| `web/src/themes.rs` | A small program, run by `web/build.sh`, that writes each theme's facts and sprites or labels to `web/www/themes/<id>.json`, and every theme's top tile to `top-tiles.json` for the theme tree. |
| `web/src/colors.rs` | Test only: checks every page color scheme in `web/www/style.css` for complete tokens and readable contrast, and every theme's tile colors for readable ink and distinct Tetris pieces. |
| `web/src/sprites/` | Pixel art for the themes drawn with sprites, one file per theme. `mod.rs` lists which themes have sprites. |
| `web/src/labels/` | Short text labels, such as IPA symbols, for the themes drawn with labels. `mod.rs` lists which themes have labels. |
| `web/www/app.js` | Page logic: rendering, animation, keys, swipes, saved game, best score, theme and theme tree. |
| `web/www/cloud.js` | Saved values for guests and accounts, statistics, and merging and syncing cloud saves. |
| `web/www/tetris.js` | Tetris on the page: canvas drawing, key repeat, touch gestures and the frame loop. `app.js` loads it with the release's `?v=`. |
| `web/www/trackpad.js` | Tells two-finger trackpad swipes from momentum and mouse wheels, without touching the page. `watchTrackpad` in `app.js` uses it. Tested by `tests/trackpad.mjs`. |
| `web/www/style.css`, `web/index.template.html` | The page itself, including the theme palettes. Edit the template, not the generated `web/www/index.html`. |
| `web/www/manifest.webmanifest` | Lets players add the game to a home screen, where it opens without browser bars. |
| `web/www/404.html` | The page served for unknown paths. Standalone, with its own styles. |
| `web/build.sh` | Compiles the game and generates `web/www/stardust.wasm`, `web/www/themes/` and `web/www/index.html`, all gitignored. |

Keep game rules in `core` so they can be tested without a browser. Tests live in a `#[cfg(test)]` module in the file they cover.

`web/src/lib.rs` and `web/www/app.js` are two sides of one interface, including the packed integers for moves, so change them together. Nothing type-checks that interface, and `cargo test` doesn't run the page. The same goes for the theme files: `web/src/themes.rs` writes them, and `readThemeFile` and `readTopTiles` in `app.js` read them.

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
- A theme has 12 tiers, or 11. On boards with an 11-tier mode, a 12-tier theme skips its `extra_tier`, so the 4x4 board keeps the tiers it had before. The extra tier is never the top one, so the win message suits every board. An 11-tier theme has no extra tier (`None`) and fits only 11-tier boards (`Theme::fits`): it can't be chosen on other boards, and changing to one, or loading a saved theme with a board it doesn't fit, falls back to the first theme, which must fit every board. Tetris climbs all 12 tiers, so it takes only 12-tier themes (`tetris::theme_fits`). Tile colors (`--tile-N` in `style.css`) follow the theme's tier, not the rank.
- Each theme has one fact per tier (`facts::for_theme`), which the page shows below the board, or under its tier in the info dialog on phones. A fact is a full paragraph in a literary tone, at most `MAX_FACT_CHARS`, and still true: check every claim against a reliable source. Facts live in `core/src/facts/<theme id>.rs`, with `-` in the id written as `_`, one entry per tier in tier order, and `core/src/facts/mod.rs` lists each file. Don't open a fact with the tier's name, because the page shows the name in front of it.
- Switching is allowed only before the first move, while the win message shows, or when the game is over (`Game::can_switch_theme`). Boards follow the same rule (`Game::can_switch_mode`), and changing board starts a new game.
- Unlocking a theme in the theme tree follows the same rule (`Game::can_unlock` and `Tetris::can_unlock`), so players unlock through `Game::unlock` or `Tetris::unlock`, never `Unlocks::unlock` directly. The tree can still be opened mid-game, and an affordable theme there says it can be unlocked when the game ends.
- Every tier needs a glyph, unique within its theme: the emoji shown until its sprite or label loads, or when it has none. Use a single code point that shows as an emoji on its own, with no variation selector.
- A tier's `name` (at most `MAX_NAME_LEN` bytes) fits the smallest tiles. A name too long for them is shortened with a full stop where the word divides, using `abbreviated_tier`, and `full_name` keeps the whole name (at most `MAX_FULL_NAME_CHARS`). The page shows the full name, and tiles fall back to the short name when the full one is wider than the tile. Other tiers use `tier`, which sets both to the same name.
- Adding a theme takes its entry in `THEMES` in `core/src/lib.rs`, its facts file listed in `core/src/facts/mod.rs`, its sprites file listed in `web/src/sprites/mod.rs` (or its labels), a CSS palette in `web/www/style.css`, and a node in `TREE` in `core/src/tree.rs`: one line with its id, branch, cost and the nodes it requires, after them. The build writes its `web/www/themes/<id>.json`, so nothing else on the page needs to know about it. Tests check that every theme has its facts and is in the tree once, and that its tile colors differ and are readable under their ink.

**Theme tree**
- Only the root (Scale, the default) is unlocked at first, for new and existing players. A saved theme that's locked falls back to it.
- Merges earn stardust (`dust_for_move`), which adds up across games and boards. Unlocking spends it, needs every required node unlocked, and is allowed only when switching themes is (`Game::can_unlock`).
- `Game::theme_available` is the one place that decides whether a theme can be chosen: unlocked and fitting the board.
- Unlocks are kept by theme id, so a node stays unlocked when what it requires changes.
- Retiring a node means one line in `RETIRED` in `core/src/tree.rs`, with the id and cost it had: players who unlocked it get the cost back when their unlocks load, because the page stops subtracting it from what they earned. That can only happen once.
- Saves: the `localStorage` key `stardust-unlocks` holds versioned JSON (`{"v":1,"dust":N,"unlocked":[ids]}`), which older cached pages also read and write, and `stardust-ledger` holds the earnings and costs behind that balance. Other unknown ids are skipped, an invalid save starts fresh (only the root, no stardust), and save failures never interrupt the game.
- Themes drawn with sprites are listed in `web/src/sprites/mod.rs`, and each has its own file there. Sprites stay 16x24 with at most 15 colors plus transparency, like SNES sprites, and in tier order. Tests check all of this.
- Themes drawn with text labels are listed in `web/src/labels/mod.rs`, one label per tier in tier order, each short (at most `MAX_CHARS`) and unique within its theme. A theme uses sprites or labels, never both. Each theme with labels sets its font stack in `--label-font` in `style.css`.

**Tetris**
- Tetris is a mode after the merge boards, with id `tetris`: the web exports number it `MODES.len()`, and its best score is `stardust-best-tetris`. It isn't in `MODES`, because none of a `Mode`'s fields fit it.
- Themes skin it without changing its rules. Each piece is drawn as a fixed tier (`PIECE_TIERS`, never the top one), and level N stands for tier N, so level 12 shows the win message. Only themes with 12 tiers fit it (`tetris::theme_fits`), and switching to Tetris with one that doesn't falls back to the default theme. A test in `web/src/colors.rs` checks that the piece tiers have clearly different colors in every theme, so a new theme must pass it too.
- Pieces don't fall until the first action, so themes and boards can change until then, as before a merge game's first move.
- Gravity is capped at level 8 (`GRAVITY_MS`) to keep motion calm. Pieces move a whole cell at a time, and cleared rows disappear at once, with no flash.
- The page pauses a game when it's hidden or loses focus.

**Best score**
- Each mode keeps its own best score. In `localStorage`, the first mode's (4x4) key is `stardust-best` and others add `-<mode id>`, each a plain integer. Keep that format so existing scores still load.
- Save failures must never interrupt the game.

**Input and animation**
- Queued input skips animation, so fast play never lags.
- Keep motion calm. The maintainer finds fast or scaling animation uncomfortable, so use no scale, bounce or flash. Slides take about 200ms, because the maintainer found 300ms sluggish, and merged tiles appear instantly when the slide ends. The end of a game fades in after the last move, and the board grays only slightly.

**Web**
- Tiles must stay square at every screen size, including phones. Their width and height use the same formula so content can't stretch them.
- The page uses no build step and no JavaScript dependencies. It loads the module with plain `WebAssembly.instantiate`.
- A two-finger trackpad swipe over the board moves the tiles once, the way the fingers go, and its momentum must never move them again. Off the board, vertical swipes scroll the page. Sideways ones never go back or forward, but still scroll wide content in dialogs. Safari decides on back or forward from a gesture's first event, so `watchTrackpad` must cancel from that one.
- Browsers don't say whether a wheel event came from a mouse, so `isMouseWheel` guesses, to let mice scroll the page over the board. Its comment lists where it can be wrong.
- `localStorage` can be blocked, so best-score failures must never interrupt the game.
- Unlocking a theme opens a celebration dialog with a soft chime synthesized with the Web Audio API (no audio files). Sound is on by default, and the switch in the Colors dialog (and on the celebration) saves "off" in `localStorage` key `stardust-sound`. Audio and storage failures must be silent. Its sparkles only fade and drift, and are left out when the player prefers reduced motion.
- Facts, sprites and labels load only when needed, and must stay out of the WebAssembly file: don't use them from `web/src/lib.rs`. The current theme's file loads at startup alongside the game, others when chosen, and `top-tiles.json` when the tree opens. `fetchThemeFile` in `app.js` is the only place that knows where they come from.
- Play never waits for a theme file. Until it arrives, or if it fails, tiles show their emoji and the fact is hidden. `refreshPictures` then swaps the pictures in place, wherever `createPicture` drew one, and nothing else may move, resize or animate.
- A page left open across a deploy gets the new release's theme files, because Pages ignores `?v=`. Each file therefore names its tiers, and one that doesn't match the tiers the page knows, or is malformed, counts as a failed download.
- Phones (the `phone` query in `app.js`, repeated in `style.css`) show only the scores, the board and two icons, on a page that never scrolls. The board is centered on the screen with equal space on both sides, so the scores and icons fit beside it, clear of the safe areas. Tablets and desktops keep the full layout.
- On phones, `placeControls` moves the page's own controls into the settings dialog and the tier list into the info dialog, to the slots marked `data-holds` in the template, and back when the screen changes. Add a control to the page once, then give it a slot. Tetris pauses behind both dialogs, and its overlay's Resume button continues it, because phones have no pause button. A dot on the settings icon means the account button says something other than "Account".
- How to play is in the popover of the "?" beside the title, never printed under the board. Phones show it in the settings dialog instead. `renderHelp` in `app.js` picks the paragraph for the board and device, and points the board's `aria-describedby` at it. Escape there closes only the popover, so it doesn't also pause Tetris.
- Page color schemes (Colors, `data-colors` on `<html>`) color only the page around the board, never the tiles, so they can change at any time. Each scheme sets every token in its `style.css` block and must pass the contrast test in `web/src/colors.rs`. When adding one, add it to that test's `SCHEMES` and to `COLOR_SCHEMES` in `app.js`. Auto (no attribute) follows the device, and its light block must stay a copy of Catppuccin Latte's.
- The choice is saved in `localStorage` key `stardust-colors`, and a small inline script in the template's head applies it before the page draws. Keep that script tiny and safe when storage fails.
- Copies of an account's save merge on their own with `mergeSaves` in `web/www/cloud.js`, described in [BACKEND.md](BACKEND.md). Merging must stay commutative, associative and idempotent, never lose an unlock and never create stardust. Never replace a board that has unsynced moves, a slide in motion or a running Tetris round. Pass `played = false` to `saveGame` for saves the player didn't cause, because the most recently played game wins. A new saved key needs a merge rule, and a place in `SAVED` there and in `functions/api/save.js`.
- Saved games in `localStorage` key `stardust-game` belong to real players. A format change must keep loading older versions (currently v3, which added the mode and blocked cells and still accepts v1 and v2 as 4x4 games), and an invalid save must start a fresh game rather than crash. Tetris games aren't saved mid-play: the save is just `{ v: 3, mode: "tetris" }`, so a reload returns to Tetris.

## Dependencies

The game uses no crates. Pages Functions use `oauth4webapi` for Google sign-in. Run `npm ci --ignore-scripts` and `node --test tests/backend.mjs` for backend changes. `node --test tests/trackpad.mjs` tests trackpad swipes and needs no packages. Ask the maintainer before adding a crate or a JavaScript package.

## Checking changes in a browser

Unit tests don't run the page, so run web changes in a real browser, at a desktop size and a phone size, and try both keys and touch. To check an animation, sample positions frame by frame: timing and end states can look right when a tile actually jumps. Chrome's device emulation is useful, but it isn't the same as a real phone, so say so in the PR if you haven't used one.

## Deployment

The game is live at https://stardust.jklafka.cloud. It's a Cloudflare Pages project named `stardust` (`stardust-dww.pages.dev`), connected to this repo. Every merge to `main` redeploys automatically, so merging ships to players. Each pull request gets a Cloudflare preview at `<branch>.stardust-dww.pages.dev`.

- Build output directory: `web/www`
- Caching: the custom domain lets browsers cache `.js` and `.css` for 4 hours, but not HTML or `.wasm`, and `*.pages.dev` doesn't show this. `web/build.sh` stamps a `?v=` release hash into the asset links so a browser can't mix old code with a new game file. Every asset the page loads must keep carrying that version, including the theme files, which also count toward the hash. Cloudflare doesn't cache `.json` by default, so browsers should recheck theme files as they do `.wasm`.
- Build command: `curl -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal --target wasm32-unknown-unknown && . "$HOME/.cargo/env" && ./web/build.sh`
- Build settings live in the Cloudflare dashboard, not in this repo.
- `web/www/404.html` is served for unknown paths, with status 404, so its links must be root-absolute (such as `/`).

## Git workflow

GitHub Actions (`.github/workflows/ci.yml`) runs `cargo fmt --check`, `cargo test`, the backend tests and the web build, on every PR and every push to `main`. It doesn't run clippy or test the page in a browser, and `main` has no branch protection, so GitHub won't block a merge on its own. Never push directly to `main`.

1. Work on a branch.
2. Before opening a PR, make sure `cargo fmt --check`, `cargo test` and `cargo clippy --all-targets -- -D warnings` pass. For web changes, also check them in a browser as above.
3. Open a PR that explains what changed, what was tested, and what wasn't.
4. Wait for CI (`gh pr checks --watch`). Once it passes, you may merge without further sign-off: `gh pr merge --squash --delete-branch`

Commit `Cargo.lock`. Keep plans and feature ideas in GitHub Issues, not in this file.
