//! sega-launcher: one launcher for the Sega arcade racers on TeknoParrot
//! dumps. This file wires the command line (`rea_launcher::hub::cli`) to
//! the window, the sessions and the messages; the decisions live in
//! `sega-core`.

// a GUI program on Windows: no console window on a double click; commands
// reach the terminal that started them (console::attach_parent)
#![cfg_attr(windows, windows_subsystem = "windows")]

#[cfg(unix)]
mod board;
mod input;
mod paths;
mod session;
mod ui;

use std::process::ExitCode;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use rea_launcher::cfg::Value;
use rea_launcher::hub::cli::{
    self, BAD_COMMAND_LINE, CliSpec, Invocation, Mode, OK, REFUSED, TestOption,
};
use rea_launcher::hub::{HubConfig, HubPaths, display_path, typed_path};
use rea_launcher::library::{Found, HashCache, Scan};
use rea_launcher::log::Log;
use rea_launcher::wheel::Script;
use rea_launcher_ui::report::{self, Link};
use rea_launcher_win32::report::{Audience, Mode as Says, Run};
use sega_core::catalog::{self, GAMES, Game, Host, Route, Support};
use sega_core::input::Button;
use sega_core::settings::{self, Look, Settings};

use crate::session::{Display, Input};

/// The window's title; it differs from every game's (STANDARDS "One instance").
pub const WINDOW_TITLE: &str = "Sega Racing Launcher";
/// The single-instance lock's name.
const INSTANCE: &str = "rea-sega-launcher";
const ISSUES: &str =
    "https://github.com/akitaonrails/rea-teknoparrot-sega-series/issues/new/choose";

/// The games' ids, as `--play` takes them.
const SLUGS: [&str; GAMES.len()] = {
    let mut v = [""; GAMES.len()];
    let mut i = 0;
    while i < v.len() {
        v[i] = GAMES[i].slug;
        i += 1;
    }
    v
};

/// What the command line knows.
const CLI: CliSpec = CliSpec {
    program: "sega-launcher",
    about: "the Sega arcade racers on TeknoParrot dumps",
    games: &SLUGS,
    options: settings::OPTIONS,
    style: settings::STYLE,
    paths: paths::FIELDS,
    offers: None,
    test_options: &[TestOption {
        flag: "--input-script",
        help: "timed inputs (windowsarcadeloader and Chihiro games)",
        refuses: Some(script_refused),
    }],
};

/// A game's settings ([`settings::load`]: the first time, the recommended
/// look for `screen`); each line its file couldn't read goes to `warn`.
fn load_settings(
    paths: &HubPaths,
    game: &Game,
    screen: Option<(u32, u32)>,
    warn: impl Fn(&str),
) -> Result<Settings, String> {
    let file = paths.settings(game.slug);
    let (s, problems) = settings::load(&file, game, screen)
        .map_err(|e| format!("couldn't read {}: {e}", display_path(&file)))?;
    problems.iter().for_each(|p| warn(p));
    Ok(s)
}

/// A warning of the command line, on stderr.
fn warn(text: &str) {
    eprintln!("warning: {text}");
}

/// The family's view of this run, for who sees its messages.
fn run_of(inv: &Invocation) -> Run {
    Run {
        command: inv.is_command(),
        no_window: inv.no_window(),
        settings_only: false,
        linux: inv.linux,
    }
}

const REMOVE_LIBRARY: &str = "--remove-library";

fn usage() -> String {
    format!(
        "{}\n  sega-launcher --remove-library <folder>  remove a library folder (repeatable)\n",
        cli::usage(&CLI)
    )
}

fn split_remove_libraries(args: &[String]) -> Result<(Vec<String>, Vec<String>), String> {
    let mut removed = Vec::new();
    let mut rest = Vec::new();
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.strip_prefix(REMOVE_LIBRARY) {
            Some("") => removed.push(it.next().ok_or("--remove-library needs a folder")?.clone()),
            Some(v) if v.starts_with('=') => {
                let v = &v[1..];
                if v.is_empty() {
                    return Err("--remove-library needs a folder".into());
                }
                removed.push(v.to_string());
            }
            _ => rest.push(a.clone()),
        }
    }
    Ok((removed, rest))
}

fn main() -> ExitCode {
    // a Flycast board the session started (F355): become Flycast
    #[cfg(unix)]
    if let Some(flycast) = std::env::var_os(sega_core::launch::FLYCAST_ENV) {
        return board::exec(flycast);
    }
    #[cfg(windows)]
    if std::env::args().len() > 1 {
        rea_launcher_win32::console::attach_parent();
    }
    let args: Vec<String> = std::env::args().skip(1).collect();
    let parsed = split_remove_libraries(&args).and_then(|(removed, rest)| {
        let mut inv = cli::parse(&CLI, rest)?;
        if !removed.is_empty() && inv.mode == Mode::Window {
            inv.mode = Mode::Configure;
        }
        Ok((removed, inv))
    });
    let (remove_libraries, inv) = match parsed {
        Ok(pair) => pair,
        Err(e) => {
            eprintln!("{e}\n\n{}", usage());
            return ExitCode::from(BAD_COMMAND_LINE);
        }
    };
    if inv.mode == Mode::Help {
        print!("{}", usage());
        return ExitCode::from(OK);
    }
    let paths = HubPaths::discover(&paths::dirs());
    let log = Log::new(paths.log());
    let says = match Audience::of(run_of(&inv), false).mode() {
        Says::Command { interactive } => report::Mode::Command { interactive },
        Says::Play { interactive } => report::Mode::Play { interactive },
    };
    let fail = |text: &str| {
        let link = Link {
            label: "Report a problem",
            url: ISSUES,
        };
        rea_launcher_ui::hub::fatal(&ui::THEME, &log, text, Some(link), says);
    };
    let changes_cfg = writes(&inv) || !remove_libraries.is_empty();
    let _instance = if !needs_lock(&inv, &remove_libraries) {
        None
    } else {
        match rea_launcher::instance::single(INSTANCE) {
            Ok(guard) => Some(guard),
            Err(running) if inv.is_action() || changes_cfg => {
                fail(
                    "The Sega Racing Launcher is already open. Close it first (or end it from \
                     Task Manager if it isn't responding), then try again.",
                );
                return ExitCode::from(running.exit_code() as u8);
            }
            Err(_) => {
                eprintln!(
                    "The Sega Racing Launcher is already open (end it from Task Manager if it \
                     isn't responding)."
                );
                return ExitCode::from(OK);
            }
        }
    };
    match run_mode(&paths, &inv, &remove_libraries) {
        Ok(code) => ExitCode::from(code),
        Err(e) => {
            fail(&e);
            ExitCode::from(REFUSED)
        }
    }
}

fn run_mode(paths: &HubPaths, inv: &Invocation, remove_libraries: &[String]) -> Result<u8, String> {
    session::cleanup_stale_subst_drives(&paths.data);
    let mut config = paths::config(paths)
        .map_err(|e| format!("couldn't read {}: {e}", display_path(&paths.config_file())))?;
    if writes(inv) || !remove_libraries.is_empty() {
        configure(paths, &mut config, inv, remove_libraries)?;
    }
    match &inv.mode {
        Mode::Window => ui::run(paths.clone()).map(|()| OK),
        Mode::Help | Mode::Configure => Ok(OK),
        Mode::List => list(&config),
        Mode::Check(game) => check(paths, &config, game.as_deref()),
        Mode::Set(slug) => {
            set(paths, game_of(slug), inv)?;
            Ok(OK)
        }
        Mode::Play(slug) => {
            let game = game_of(slug);
            set(paths, game, inv)?;
            play(paths, &config, game, inv)
        }
    }
}

/// A game the parser checked.
fn game_of(slug: &str) -> &'static Game {
    catalog::by_slug(slug).expect("checked by the parser")
}

/// The library folders and paths of the command line saved in `launcher.cfg`.
fn configure(
    paths: &HubPaths,
    config: &mut HubConfig,
    inv: &Invocation,
    remove_libraries: &[String],
) -> Result<(), String> {
    for dir in remove_libraries {
        config.remove_library(&typed_path(dir, rea_launcher::hub::PathKind::Folder, "")?);
    }
    for dir in &inv.libraries {
        let typed = dir.to_string_lossy();
        config.add_library(&typed_path(
            &typed,
            rea_launcher::hub::PathKind::Folder,
            "",
        )?);
    }
    for (n, (given, field)) in inv.paths.iter().zip(paths::FIELDS).enumerate() {
        if let Some(p) = given {
            config.paths[n] = Some(typed_path(&p.to_string_lossy(), field.kind, field.empty)?);
        }
    }
    config
        .save(&paths.config_file(), paths::FIELDS)
        .map_err(|e| format!("Could not save the settings: {e}"))
}

/// The options of the command line over `s`: a look first (for
/// `screen`), so the flags after it win; a picture flag makes the look
/// custom, as a picture row does in the window.
fn apply_options(inv: &Invocation, s: &mut Settings, game: &Game, screen: Option<(u32, u32)>) {
    inv.apply_options(settings::OPTIONS, &["look"], |spec, v| match v {
        Value::Choice(key) if spec.key == "look" => {
            if let Some(look) = Look::from_key(key) {
                look.apply(s, game.native, screen);
            }
        }
        v => {
            let _ = s.apply(spec.key, v);
        }
    });
    if inv
        .options
        .iter()
        .any(|(k, _)| settings::PICTURE.contains(k))
    {
        s.look = None;
    }
}

/// The screen the command line knows: Windows asks the system; on Linux
/// it is unknown (no window, maybe no display), and a look decided for it
/// is used for that run only.
fn screen() -> Option<(u32, u32)> {
    #[cfg(windows)]
    return rea_launcher_win32::display::screen_size();
    #[cfg(not(windows))]
    None
}

/// The options of the command line saved into the game's settings: the
/// keys they changed (a look decided for this run only stays out).
fn set(paths: &HubPaths, game: &Game, inv: &Invocation) -> Result<(), String> {
    if inv.options.is_empty() {
        return Ok(());
    }
    let base = load_settings(paths, game, screen(), warn)?;
    let mut s = base.clone();
    apply_options(inv, &mut s, game, screen());
    let given: Vec<&str> = inv.options.iter().map(|(k, _)| *k).collect();
    settings::write_over(&paths.settings(game.slug), &s, &base, &given)
        .map_err(|e| format!("Could not save the options: {e}"))
}

/// Why game `id` doesn't take `--input-script`: only windowsarcadeloader
/// and xbased games read the launcher's input pipe; the others read the
/// controls themselves (the script would be ignored).
fn script_refused(id: &str) -> Option<&'static str> {
    let piped =
        catalog::by_slug(id).is_some_and(|g| matches!(g.route, Route::Wal { .. } | Route::Xbased));
    (!piped).then_some(
        "it reads its controls itself (the script feeds windowsarcadeloader and Chihiro games)",
    )
}

/// Whether this run saves library folders or paths in `launcher.cfg`.
fn writes(inv: &Invocation) -> bool {
    !inv.libraries.is_empty() || inv.paths.iter().any(Option::is_some)
}

/// Whether this run takes the single-instance lock: everything but a
/// `--list` that writes nothing (it only reads, so it works while the
/// window is open).
fn needs_lock(inv: &Invocation, remove_libraries: &[String]) -> bool {
    !matches!(inv.mode, Mode::List | Mode::Check(_)) || writes(inv) || !remove_libraries.is_empty()
}

fn state(game: &Game) -> String {
    match game.support_on(Host::current()) {
        Support::Ready => "ready".to_string(),
        Support::Unverified(note) => format!("starts; {note}"),
        Support::Blocked(why) => format!("not yet: {why}"),
    }
}

/// The games in the library folders; what couldn't be read is said on stderr.
fn scan(config: &HubConfig) -> Result<Scan<Game>, String> {
    if config.libraries.is_empty() {
        return Err("No game folder yet: run with --library <folder>.".into());
    }
    let scan = catalog::library(HashCache::default()).scan(&config.libraries);
    for problem in &scan.problems {
        warn(&format!("couldn't read {problem}"));
    }
    Ok(scan)
}

fn list(config: &HubConfig) -> Result<u8, String> {
    for e in scan(config)?.entries {
        let dir = display_path(&e.dir);
        match &e.found {
            Found::Known { game, edition } => println!(
                "{:<7} {:<30} {:<36} {}\n        {dir}",
                game.slug,
                game.title,
                edition.label,
                state(game)
            ),
            Found::Unknown { file, digest } => {
                println!("unknown {file} (SHA-256 {digest}): report it at {ISSUES}\n        {dir}")
            }
        }
    }
    Ok(OK)
}

/// Whether each game (or the one named) could start now: found in the
/// library, a known edition, supported here, its components in place. The
/// unknown builds reported are the named game's only.
fn check(paths: &HubPaths, config: &HubConfig, only: Option<&str>) -> Result<u8, String> {
    let found = scan(config)?;
    let by_game = found.by_game();
    let asked = |g: &Game| only.is_none_or(|s| s == g.slug);
    let mut problems = 0;
    for game in GAMES.iter().filter(|g| asked(g)) {
        let verdict = match by_game.get(&game.id) {
            None => Err("not in your game folders".to_string()),
            Some(_) => match game.support_on(Host::current()) {
                Support::Blocked(why) => Err(format!("not yet: {why}")),
                _ => session::check_components(game, paths)
                    .map(|()| state(game))
                    .map_err(|e| format!("{e:#}")),
            },
        };
        match verdict {
            Ok(s) => println!("{:<7} ok: {s}", game.slug),
            Err(e) => {
                problems += 1;
                println!("{:<7} {e}", game.slug);
            }
        }
    }
    for e in &found.entries {
        if let Found::Unknown { file, digest } = &e.found
            && GAMES.iter().any(|g| asked(g) && g.main_file == file)
        {
            problems += 1;
            println!(
                "unknown {file} (SHA-256 {digest}) in {}: report it at {ISSUES}",
                display_path(&e.dir)
            );
        }
    }
    Ok(if problems == 0 { OK } else { REFUSED })
}

fn play(
    paths: &HubPaths,
    config: &HubConfig,
    game: &'static Game,
    inv: &Invocation,
) -> Result<u8, String> {
    let found = scan(config)?;
    let entry = found
        .by_game()
        .get(&game.id)
        .map(|e| (*e).clone())
        .ok_or_else(|| format!("{} is not in your game folders.", game.title))?;
    let settings = load_settings(paths, game, screen(), warn)?;
    let display = if inv.test.headless {
        Display::Headless
    } else {
        Display::Screen
    };
    let prepared = session::prepare(paths, paths::bios(config), game, &entry, &settings, display)
        .map_err(|e| format!("{e:#}"))?;
    let stop = Arc::new(AtomicBool::new(false));
    for sig in [signal_hook::consts::SIGINT, signal_hook::consts::SIGTERM] {
        let _ = signal_hook::flag::register(sig, Arc::clone(&stop));
    }
    if let Some(secs) = inv.test.seconds {
        let stop = Arc::clone(&stop);
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_secs(secs));
            stop.store(true, Ordering::SeqCst);
        });
    }
    let devices = (!inv.test.no_input
        && inv.test.script.is_none()
        && matches!(game.route, Route::Wal { .. } | Route::Xbased))
    .then(|| input::service(paths, &input::bindings(paths, warn)));
    let feed = if let Some(f) = &inv.test.script {
        let text = std::fs::read_to_string(f).map_err(|e| format!("{}: {e}", f.display()))?;
        let script = Script::parse::<Button>(&text).map_err(|e| format!("{}: {e}", f.display()))?;
        Input::Script(script)
    } else if let Some(i) = &devices {
        Input::Devices {
            tx: i.sender(),
            tuning: input::tuning(&settings),
        }
    } else {
        Input::None
    };
    let status =
        session::run(&prepared, &config.libraries, &feed, stop).map_err(|e| format!("{e:#}"))?;
    eprintln!(
        "{} ended ({status}); log: {}",
        game.title,
        display_path(&prepared.runtime.join("session.log"))
    );
    Ok(OK)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rea_launcher::gamescope::{Size, Upscaler};
    use rea_launcher::wheel::SteeringLock;

    fn parse_v(v: &[&str]) -> Invocation {
        cli::parse(&CLI, v.iter().map(|s| s.to_string())).unwrap()
    }

    fn paths_in(t: &std::path::Path) -> HubPaths {
        HubPaths {
            data: t.into(),
            components: t.join("c"),
            dev_assets: None,
        }
    }

    #[test]
    fn set_saves_the_flags_and_keeps_the_players_lines() {
        let t = tempfile::tempdir().unwrap();
        let p = paths_in(t.path());
        std::fs::create_dir_all(t.path().join("settings")).unwrap();
        std::fs::write(p.settings("sr3"), "# mine\nupscaler = nis\n").unwrap();
        let inv = parse_v(&[
            "--set",
            "sr3",
            "--render",
            "2560x1440",
            "--steering-lock",
            "900",
        ]);
        set(&p, game_of("sr3"), &inv).unwrap();
        let text = std::fs::read_to_string(p.settings("sr3")).unwrap();
        assert!(text.starts_with("# mine\nupscaler = nis\n"), "{text}");
        assert!(text.contains("render = 2560x1440"));
        assert!(text.contains("steering_lock = 900"));
    }

    #[test]
    fn every_option_flag_reaches_its_settings_key() {
        let inv = parse_v(&[
            "--set",
            "sr3",
            "--render",
            "1920x1080",
            "--output",
            "2560x1440",
            "--upscaler",
            "nis",
            "--sharpness",
            "3",
            "--fullscreen",
            "off",
            "--steering-lock",
            "540",
            "--force-feedback",
            "80",
            "--invert-ffb",
            "on",
            "--deadzone",
            "9",
            "--lan-cabinets",
            "4",
            "--cabinet-id",
            "2",
        ]);
        let mut s = Settings::default();
        apply_options(&inv, &mut s, game_of("sr3"), None);
        assert_eq!(s.render, Some(Size::new(1920, 1080)));
        assert_eq!(s.output, Size::new(2560, 1440));
        assert_eq!(s.upscaler, Upscaler::Nis);
        assert_eq!(s.sharpness, 3);
        assert!(!s.fullscreen);
        assert_eq!(s.steering_lock, SteeringLock::Degrees(540));
        assert_eq!(s.force_feedback, Some(80));
        assert!(s.invert_ffb);
        assert_eq!(s.deadzone, 9);
        assert_eq!(s.lan_cabinets, 4);
        assert_eq!(s.cabinet_id, 2);
        let keys: Vec<_> = inv.options.iter().map(|(k, _)| *k).collect();
        for spec in settings::OPTIONS.iter().filter(|s| s.key != "look") {
            assert!(keys.contains(&spec.key), "{} untested", spec.key);
        }
    }

    #[test]
    fn a_picture_flag_without_a_look_makes_the_look_custom() {
        let mut s = Settings::default();
        Look::Recommended.apply(&mut s, Size::new(1280, 720), None);
        let inv = parse_v(&["--set", "src", "--render", "1280x720"]);
        apply_options(&inv, &mut s, game_of("src"), None);
        assert_eq!(s.look, None, "the values no longer match the look");
        assert_eq!(s.render, Some(Size::new(1280, 720)));
        // a wheel flag leaves the picture, and its look, alone
        Look::Recommended.apply(&mut s, Size::new(1280, 720), None);
        apply_options(
            &parse_v(&["--set", "src", "--deadzone", "3"]),
            &mut s,
            game_of("src"),
            None,
        );
        assert_eq!(s.look, Some(Look::Recommended));
    }

    #[test]
    fn a_look_sets_its_values_and_a_picture_flag_after_it_makes_it_custom() {
        let inv = parse_v(&["--play", "src", "--look", "steam_deck", "--deadzone", "3"]);
        let mut s = Settings::default();
        apply_options(&inv, &mut s, game_of("src"), None);
        assert_eq!(s.look, Some(Look::SteamDeck));
        assert_eq!(s.output, Size::new(1280, 800));
        let inv = parse_v(&["--play", "src", "--look", "steam_deck", "--upscaler=fsr"]);
        apply_options(&inv, &mut s, game_of("src"), None);
        assert_eq!(s.upscaler, Upscaler::Fsr, "the flag wins over the look");
        assert_eq!(s.look, None, "and the look is custom, as in the window");
    }

    #[test]
    fn an_input_script_is_refused_for_a_game_that_reads_its_controls_itself() {
        let script = |g: &str| {
            cli::parse(
                &CLI,
                ["--play", g, "--input-script", "s.txt"].map(String::from),
            )
        };
        for g in ["src", "or2sp", "cthr"] {
            assert!(script(g).is_ok(), "{g}");
        }
        for g in ["or2sdx", "f355"] {
            let why = script(g).unwrap_err();
            assert!(
                why.contains("--input-script") && why.contains("windowsarcadeloader"),
                "{why}"
            );
        }
        assert!(cli::usage(&CLI).contains(
            "--input-script <file>    timed inputs (windowsarcadeloader and Chihiro games)"
        ));
    }

    #[test]
    fn only_a_list_that_writes_nothing_goes_without_the_lock() {
        let none: [String; 0] = [];
        let rem = ["old".to_string()];
        assert!(!needs_lock(&parse_v(&["--list"]), &none));
        assert!(needs_lock(&parse_v(&["--list"]), &rem));
        assert!(needs_lock(
            &parse_v(&["--list", "--library", "/games"]),
            &none
        ));
        assert!(needs_lock(&parse_v(&["--list", "--bios", "/bios"]), &none));
        assert!(!needs_lock(&parse_v(&["--check"]), &none));
        assert!(needs_lock(&parse_v(&["--check"]), &rem));
        assert!(needs_lock(
            &parse_v(&["--check", "--library", "/games"]),
            &none
        ));
        assert!(needs_lock(&parse_v(&[]), &none));
    }

    #[test]
    fn remove_library_updates_saved_libraries() {
        let t = tempfile::tempdir().unwrap();
        let p = paths_in(t.path());
        let a = t.path().join("a");
        let b = t.path().join("b");
        std::fs::create_dir_all(&a).unwrap();
        std::fs::create_dir_all(&b).unwrap();
        let mut cfg = HubConfig::new(paths::FIELDS);
        let add = parse_v(&[
            "--library",
            a.to_str().unwrap(),
            "--library",
            b.to_str().unwrap(),
        ]);
        configure(&p, &mut cfg, &add, &[]).unwrap();
        let (removed, rest) =
            split_remove_libraries(&["--remove-library".into(), a.to_str().unwrap().into()])
                .unwrap();
        assert!(rest.is_empty());
        configure(&p, &mut cfg, &parse_v(&[]), &removed).unwrap();
        let saved = paths::config(&p).unwrap();
        assert_eq!(saved.libraries, vec![b]);
    }

    #[test]
    fn the_settings_heading_names_commands_the_usage_has() {
        let usage = cli::usage(&CLI);
        let words: Vec<&str> = settings::HEADING.split_whitespace().collect();
        let named: Vec<&str> = words
            .windows(2)
            .filter(|w| w[0].starts_with("--") && w[1].starts_with("<id>"))
            .map(|w| w[0])
            .collect();
        assert!(!named.is_empty());
        for flag in named {
            assert!(usage.contains(&format!("{flag} <game>")), "{flag}");
        }
    }

    #[test]
    fn the_usage_lists_every_game_the_bios_and_every_option() {
        let u = cli::usage(&CLI);
        for g in GAMES {
            assert!(u.contains(g.slug));
        }
        assert!(u.contains("--bios <folder>"));
        for spec in settings::OPTIONS {
            assert!(u.contains(&spec.flag_name(settings::STYLE)), "{}", spec.key);
        }
    }

    #[test]
    fn the_window_title_is_no_games_title() {
        for g in GAMES {
            assert_ne!(g.title, WINDOW_TITLE);
        }
    }
}
