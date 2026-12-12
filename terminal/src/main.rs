use std::io::Write;
use std::process::ExitCode;
use std::time::{SystemTime, UNIX_EPOCH};

use stardust::app::App;
use stardust::{best, board, terminal, theme, unlocks};
use stardust_core::tetris::{self, Tetris};
use stardust_core::{Game, MODES};

const USAGE: &str = "\
Merge tiles from an Atom up to a Universe. Press b to change the board or to
play Tetris with the same themes, and u to unlock themes with the stardust you
earn.

Usage: stardust [--seed N]

Options:
  --seed N    seed the random tile placement
  -h, --help  show this help";

fn parse_seed() -> Result<Option<u64>, String> {
    let mut args = std::env::args().skip(1);
    let mut seed = None;
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--seed" => {
                let value = args.next().ok_or("--seed needs a value")?;
                let parsed = value
                    .parse()
                    .map_err(|_| format!("invalid seed: {value}"))?;
                seed = Some(parsed);
            }
            _ => return Err(format!("unknown argument: {arg}")),
        }
    }
    Ok(seed)
}

fn main() -> ExitCode {
    if std::env::args()
        .skip(1)
        .any(|arg| arg == "-h" || arg == "--help")
    {
        println!("{USAGE}");
        return ExitCode::SUCCESS;
    }
    let seed = match parse_seed() {
        Ok(seed) => seed.unwrap_or_else(|| {
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_or(0, |d| d.as_nanos() as u64)
        }),
        Err(message) => {
            eprintln!("{message}\n\n{USAGE}");
            return ExitCode::from(2);
        }
    };
    if !terminal::is_interactive() {
        eprintln!("Stardust needs an interactive terminal.");
        return ExitCode::FAILURE;
    }

    let index = board::load();
    let mode = MODES.get(index).unwrap_or(&MODES[0]);
    let mut game = Game::with_mode(seed, best::load(mode.id), mode);
    let mut tetris = Tetris::new(seed, best::load(tetris::ID));
    let unlocks = unlocks::load();
    // A saved theme that's locked, as every theme but the root is for a new
    // player, or that doesn't fit the saved board leaves the default.
    let saved_theme = theme::load();
    if game.theme_available(saved_theme, &unlocks) {
        game.set_theme(saved_theme);
    }
    if unlocks.theme_unlocked(stardust_core::THEMES[saved_theme].id) {
        tetris.set_theme(saved_theme);
    }
    let mut app = App::new(game, unlocks, tetris, index == board::TETRIS);
    match terminal::run(&mut app) {
        Ok(None) => {
            let _ = writeln!(
                std::io::stdout(),
                "Thanks for playing. Score {}, best {}.",
                app.score(),
                app.best()
            );
            ExitCode::SUCCESS
        }
        Ok(Some(signal)) => ExitCode::from(128 + signal as u8),
        Err(error) => {
            eprintln!("Could not set up the terminal: {error}");
            ExitCode::FAILURE
        }
    }
}
