//! One game run: build the runtime, write the loader's files, start the
//! game (on Linux in gamescope with the library read-only), feed its input,
//! wait, and leave nothing behind.

use std::fs;
use std::net::UdpSocket;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use anyhow::{Context, Result, bail};
use rea_launcher::cpus;
use rea_launcher::fsx;
use rea_launcher::gamescope::CommandLine;
use rea_launcher::hub::HubPaths;
use rea_launcher::library::Entry;
use rea_launcher::linkfarm::{self, Occupied};
use rea_launcher::session::{EARLY_END, WindowWatch, default_interface, early_end, strip_ansi};
use rea_launcher::wal::free_port_block;
use rea_launcher::wheel::Script;
use rea_launcher_native::feeder::{self, Feeding, Scripted, Tuning};
#[cfg(target_os = "linux")]
use rea_launcher_native::group::Member;
use rea_launcher_native::group::{Group, Tag};
use rea_launcher_native::supervise::{self, Feed, Hold, Log, Options, Outcome, Watcher};
use sega_core::catalog::{Game, Host, Route, Support};
use sega_core::input::StickLayout;
#[cfg(target_os = "linux")]
use sega_core::launch::Board;
use sega_core::launch::{
    self, DIRECTX_REDIST, FLYCAST_EXE, FLYCAST_PROGRAM, Places, Plan, XBASED_EXE, XBASED_PROGRAM,
};
use sega_core::runtime;
use sega_core::settings::Settings;

use crate::input::{self, Stick};
use crate::paths;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Display {
    Screen,
    /// In a headless gamescope (tests, screenshots).
    Headless,
}

pub struct Prepared {
    pub game: Game,
    pub plan: Plan,
    pub runtime: PathBuf,
    /// The launcher's data folder (runtimes, windowsarcadeloader's prefix):
    /// the game writes there, even when a library folder holds it.
    pub data: PathBuf,
    /// Bundled Linux helper binaries (`components/bin`, e.g. `cabextract`).
    pub components_bin: PathBuf,
    /// Where Flycast's Windows build sends its log ([`Places::log_port`]).
    pub log: Option<UdpSocket>,
}

/// What drives the game.
pub enum Input {
    /// The input thread (pads and wheels through SDL).
    Devices {
        tx: Sender<feeder::Command>,
        tuning: Tuning,
    },
    /// A timed script (tests).
    Script(Script),
    /// Nothing (the native loaders read SDL themselves; `--no-input`).
    None,
}

impl Input {
    /// The feed of one start: windowsarcadeloader's stick lines when the
    /// game reads them, else its input held open until the stop (a closed
    /// input tells windowsarcadeloader to quit at once).
    fn feed(&self, layout: Option<StickLayout>) -> Box<dyn Feed> {
        match (self, layout) {
            (Input::Devices { tx, tuning }, Some(l)) => {
                Box::new(Feeding::new(tx.clone(), Stick::boxed(l), *tuning))
            }
            (Input::Script(script), Some(l)) => {
                Box::new(Scripted::new(Stick::boxed(l), script.clone()))
            }
            _ => Box::new(Hold::default()),
        }
    }
}

const LINDBERGH_FILES: [&str; 5] = [
    "lindbergh",
    "lindbergh.so",
    "libssl.so.0.9.7",
    "libcrypto.so.0.9.7",
    "libopenal.so.0",
];

pub fn check_components(game: &Game, p: &HubPaths) -> Result<()> {
    let c = paths::components(p);
    let windows = Host::current() == Host::Windows;
    let need: Vec<PathBuf> = match game.route {
        Route::Lindbergh => LINDBERGH_FILES
            .into_iter()
            .map(|f| c.lindbergh.join(f))
            .collect(),
        Route::Wal { .. } if windows => vec![
            c.wal.join("arcade-launcher.exe"),
            c.wal.join("payloads"),
            c.wal.join("systemprofiles"),
        ],
        Route::Wal { .. } => vec![
            c.wal.join("arcade-launcher"),
            c.wal.join("payloads"),
            c.wal.join("systemprofiles"),
            c.runner.join("bin/wine"),
            c.directx.join(DIRECTX_REDIST),
        ],
        Route::Flycast { .. } if windows => vec![c.flycast.join(FLYCAST_EXE)],
        Route::Flycast { .. } => vec![c.flycast.join(FLYCAST_PROGRAM)],
        Route::Xbased if windows => vec![c.xbased.join(XBASED_EXE)],
        Route::Xbased => vec![c.xbased.join(XBASED_PROGRAM)],
    };
    let missing: Vec<String> = need
        .iter()
        .filter(|f| !f.exists())
        .map(|f| f.display().to_string())
        .collect();
    if !missing.is_empty() {
        bail!(
            "{} needs launcher components that are missing:\n  {}\n(the package is incomplete: unpack it again)",
            game.title,
            missing.join("\n  ")
        );
    }
    Ok(())
}

pub fn which(program: &str) -> Option<PathBuf> {
    std::env::var_os("PATH").and_then(|path| {
        std::env::split_paths(&path)
            .map(|d| d.join(program))
            .find(|p| p.is_file())
    })
}

/// Build the runtime folder and write the game's files.
pub fn prepare(
    paths: &HubPaths,
    bios_folder: Option<&Path>,
    game: &Game,
    entry: &Entry<Game>,
    settings: &Settings,
    display: Display,
) -> Result<Prepared> {
    if let Support::Blocked(why) = game.support_on(Host::current()) {
        bail!("{} can't start yet: {why}", game.title);
    }
    check_components(game, paths)?;
    let rt = paths.runtime(game.slug);
    if rt.is_dir() {
        for d in linkfarm::dangling(&rt)? {
            linkfarm::remove_link(&d)?;
        }
    }
    let ops = runtime::plan(game, &entry.dir, &rt, &linkfarm::list)
        .with_context(|| format!("reading {}", entry.dir.display()))?;
    linkfarm::apply(&rt, &ops, Occupied::Refuse)
        .with_context(|| format!("building {}", rt.display()))?;
    let saves_dir = sega_core::saves::dir(&paths.data, game.slug);
    sega_core::saves::sync_before(game, &rt, &saves_dir, Host::current())
        .context("syncing save files")?;
    if game.id == sega_core::catalog::GameId::Daytona {
        let shell_ini = rt.join("Sega/ShellData/ShellData.ini");
        let game_ini = rt.join("Sega/ShellData/GameSettings.ini");
        if shell_ini.is_file() || game_ini.is_file() {
            let shell_text = fs::read_to_string(&shell_ini).unwrap_or_default();
            let game_text = fs::read_to_string(&game_ini).unwrap_or_default();
            let (next_shell, next_game) =
                launch::patch_daytona_lan_ini(&shell_text, &game_text, settings);
            if shell_ini.is_file() && next_shell != shell_text {
                fsx::write_atomic(&shell_ini, &next_shell)
                    .with_context(|| format!("writing {}", shell_ini.display()))?;
            }
            if game_ini.is_file() && next_game != game_text {
                fsx::write_atomic(&game_ini, &next_game)
                    .with_context(|| format!("writing {}", game_ini.display()))?;
            }
        }
    }
    if matches!(game.route, Route::Xbased) {
        // Reclaim any ~400-480 MiB FATX netboot image left by v0.8.x xemu runs.
        let _ = fs::remove_file(rt.join(format!("{}.bin", game.slug)));
    }
    let mut bios = Vec::new();
    let places_list = launch::bios_places(bios_folder, &entry.dir);
    for spec in launch::bios_specs(game) {
        let found = places_list
            .iter()
            .flat_map(|d| spec.names.iter().map(move |name| d.join(name)))
            .find(|f| f.is_file());
        match found {
            Some(f) => bios.push(f),
            None if spec.optional => {}
            None => bail!(
                "{} needs {}, its board's BIOS file. Add the folder that holds it under \
                 Settings, Folders and BIOS (EmuDeck's bios folder works), or start the \
                 launcher once with --bios <folder>.",
                game.title,
                spec.names[0]
            ),
        }
    }
    // Flycast's Windows build has no output to read: it sends its log here
    let log = match game.route {
        Route::Flycast { .. } if Host::current() == Host::Windows => Some(
            UdpSocket::bind(("127.0.0.1", 0)).context("opening a local port for Flycast's log")?,
        ),
        _ => None,
    };
    // lindbergh-loader and Flycast read the wheel themselves: tell them which
    // one and how, from wheel.ini (windowsarcadeloader and xbased games are
    // fed by the input thread, which reads the same calibration)
    let emu = (display == Display::Screen
        && matches!(game.route, Route::Lindbergh | Route::Flycast { .. }))
    .then(|| input::emu_wheel(paths))
    .flatten();
    let places = Places {
        game_dir: entry.dir.clone(),
        log_port: log
            .as_ref()
            .map(|s| s.local_addr().map(|a| a.port()))
            .transpose()?,
        bios,
        // a free block of windowsarcadeloader's ports for this start
        wal_port: match game.route {
            Route::Wal { .. } => free_port_block(launch::WAL_PORT),
            _ => launch::WAL_PORT,
        },
        runtime: rt.clone(),
        wal_root: paths::wal_root(paths),
        wheel: emu.as_ref().map(|(w, _)| w.clone()),
        direct_drive: emu.as_ref().is_some_and(|(_, dd)| *dd),
    };
    let nic = default_interface(&fs::read_to_string("/proc/net/route").unwrap_or_default());
    let plan = launch::plan(
        game,
        &places,
        &paths::components(paths),
        settings,
        &nic,
        display == Display::Headless,
        Host::current(),
    )
    .map_err(anyhow::Error::msg)?;
    for (file, text) in &plan.files {
        fsx::write_atomic(file, text).with_context(|| format!("writing {}", file.display()))?;
    }
    // the plan's links: in the runtime (Flycast's), or in
    // windowsarcadeloader's root (its components and runner)
    for root in [&rt, &places.wal_root] {
        let mut links = Vec::new();
        for (at, target) in plan.links.iter().filter(|(at, _)| at.starts_with(root)) {
            if let Some(d) = at.parent() {
                links.push(linkfarm::Op::Dir(d.to_path_buf()));
            }
            links.push(linkfarm::Op::Link {
                target: target.clone(),
                at: at.clone(),
            });
        }
        linkfarm::apply(root, &links, Occupied::Refuse)?;
    }
    Ok(Prepared {
        game: *game,
        plan,
        runtime: rt,
        data: paths.data.clone(),
        components_bin: paths.components.join("bin"),
        log,
    })
}

/// Runs the game until it ends or `stop` is set, then ends everything the
/// session started; a game whose boot hangs ([`Plan::boot_hang`]) is
/// started again. A game that ended by itself at once didn't start: that
/// is an error, with the session log's reasons.
pub fn run(
    p: &Prepared,
    libraries: &[PathBuf],
    input: &Input,
    stop: Arc<AtomicBool>,
) -> Result<ExitStatus> {
    let log_path = p.runtime.join("session.log");
    let log: Log = Arc::new(Mutex::new(fs::File::create(&log_path)?));
    let tries = if p.plan.boot_hang.is_some() {
        BOOT_TRIES
    } else {
        1
    };
    let mut attempt = 1;
    loop {
        let res = run_once(p, libraries, input, &stop, &log);
        cleanup_stale_subst_drives(&p.data);
        let (outcome, hung) = res?;
        let saves_dir = sega_core::saves::dir(&p.data, p.game.slug);
        let _ = sega_core::saves::sync_after(&p.game, &p.runtime, &saves_dir, Host::current());
        if let Some(why) = didnt_start(&outcome, &fs::read_to_string(&log_path).unwrap_or_default())
        {
            bail!("{why}");
        }
        if !hung || stop.load(Ordering::SeqCst) || attempt == tries {
            return Ok(outcome.status);
        }
        attempt += 1;
        say(
            &log,
            &format!(
                "# the game's boards didn't link up at boot (a known Flycast hang): \
                 starting again, try {attempt} of {tries}"
            ),
        );
    }
}

/// Why a game that ended by itself at once didn't start (Windows refused
/// the program, the loader found something missing), from its session log.
fn didnt_start(o: &Outcome, log: &str) -> Option<String> {
    o.ended_early(EARLY_END)
        .then(|| early_end(o.ran, &o.status.to_string(), log))
        .flatten()
}

/// Returns the plain target path when a `QueryDosDeviceW` entry is a leftover
/// `DefineDosDevice` mapping pointing inside `data_dir`.
#[cfg_attr(not(windows), allow(dead_code))]
fn stale_subst_target<'a>(entry: &'a str, data_dir: &Path) -> Option<&'a str> {
    let path = entry.strip_prefix(r"\??\")?;
    let raw_base = data_dir.to_string_lossy();
    let base = raw_base
        .strip_prefix(r"\\?\")
        .unwrap_or(&raw_base)
        .replace('/', r"\")
        .trim_end_matches('\\')
        .to_ascii_lowercase();
    if base.is_empty() {
        return None;
    }
    let norm = path.replace('/', r"\").to_ascii_lowercase();
    let matches = norm == base
        || (norm.starts_with(&base) && norm.as_bytes().get(base.len()) == Some(&b'\\'));
    matches.then_some(path)
}

/// Removes any leftover `DefineDosDevice` mappings pointing inside `data_dir`
/// across `A:`..`Z:`.
#[cfg(windows)]
pub fn cleanup_stale_subst_drives(data_dir: &Path) {
    use windows_sys::Win32::Storage::FileSystem::{
        DDD_EXACT_MATCH_ON_REMOVE, DDD_RAW_TARGET_PATH, DDD_REMOVE_DEFINITION, DefineDosDeviceW,
        QueryDosDeviceW,
    };
    let wide = |s: &str| s.encode_utf16().chain([0]).collect::<Vec<u16>>();
    let mut buf = vec![0u16; 8192];
    for b in b'A'..=b'Z' {
        if matches!(b, b'C' | b'Z') {
            continue;
        }
        let device = format!("{}:", b as char);
        let dev_w = wide(&device);
        let n =
            unsafe { QueryDosDeviceW(dev_w.as_ptr(), buf.as_mut_ptr(), buf.len() as u32) } as usize;
        if n == 0 {
            continue;
        }
        for slice in buf[..n.min(buf.len())].split(|&c| c == 0) {
            if slice.is_empty() {
                continue;
            }
            let entry = String::from_utf16_lossy(slice);
            if let Some(target) = stale_subst_target(&entry, data_dir) {
                let _ = unsafe {
                    DefineDosDeviceW(
                        DDD_REMOVE_DEFINITION | DDD_EXACT_MATCH_ON_REMOVE,
                        dev_w.as_ptr(),
                        wide(target).as_ptr(),
                    ) != 0
                        || DefineDosDeviceW(
                            DDD_RAW_TARGET_PATH | DDD_REMOVE_DEFINITION | DDD_EXACT_MATCH_ON_REMOVE,
                            dev_w.as_ptr(),
                            wide(&entry).as_ptr(),
                        ) != 0
                };
            }
        }
    }
}

#[cfg(not(windows))]
pub fn cleanup_stale_subst_drives(_data_dir: &Path) {}

/// How many times a game whose boot can hang ([`Plan::boot_hang`]) is
/// started before the session gives up.
const BOOT_TRIES: u32 = 6;

/// How long a stopping game gets to save and quit before it is ended. F355's
/// master board on Windows, its game window closed, first waits out one
/// 5 s timeout for the slave board (about 6 s in all, docs/RUNTIME_NOTES.md).
const STOP_GRACE: Duration = Duration::from_secs(10);

/// How long after the start a boot hang is looked for: F355 links its
/// boards within about 50 s.
const BOOT_WINDOW: Duration = Duration::from_secs(90);

/// What marks the session's processes on Linux (its value: the runtime).
const TAG: &str = "SEGA_SESSION";

fn say(log: &Log, line: &str) {
    if let Ok(mut f) = log.lock() {
        let _ = writeln!(f, "{line}");
    }
}

/// Prepends `dir` ahead of `current` in a `PATH` environment string.
fn prepend_path(dir: &Path, current: Option<&std::ffi::OsStr>) -> Option<std::ffi::OsString> {
    let mut paths = vec![dir.to_path_buf()];
    if let Some(cur) = current.filter(|c| !c.is_empty()) {
        paths.extend(std::env::split_paths(cur));
    }
    std::env::join_paths(paths).ok()
}

/// One start of the game; whether its boot hung.
fn run_once(
    p: &Prepared,
    libraries: &[PathBuf],
    input: &Input,
    stop: &AtomicBool,
    log: &Log,
) -> Result<(Outcome, bool)> {
    let argv = session_argv(&p.plan, libraries, &p.data);
    let mut cmd = Command::new(&argv[0]);
    rea_launcher::session::scrub_proxy_env(&mut cmd);
    cmd.args(&argv[1..])
        .current_dir(&p.plan.game.cwd)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .stdin(if p.plan.input_pipe.is_some() {
            Stdio::piped()
        } else {
            Stdio::null()
        });
    if Host::current() == Host::Windows {
        cmd.envs(p.plan.game.env.iter().map(|(k, v)| (k, v)));
    }
    if Host::current() == Host::Linux && p.components_bin.is_dir() {
        let base = p
            .plan
            .game
            .env
            .iter()
            .find(|(k, _)| k == "PATH")
            .map(|(_, v)| std::ffi::OsString::from(v))
            .or_else(|| std::env::var_os("PATH"));
        if let Some(joined) = prepend_path(&p.components_bin, base.as_deref()) {
            cmd.env("PATH", joined);
        }
    }
    say(log, &format!("# {}", argv.join(" ")));
    let tag = Tag::new(TAG, p.runtime.to_string_lossy());
    #[cfg(windows)]
    let tag = match p.plan.one_cache.then(windows_cpus).flatten() {
        Some(set) => {
            say(log, &format!("# CPUs: {}", cpus::taskset_list(&set)));
            tag.cpus(&set)
        }
        None => tag,
    };
    let group = Group::spawn(&mut cmd, &tag).with_context(|| format!("starting {}", argv[0]))?;
    let mut watcher = GameWatch::new(&p.plan, log.clone(), p.log.as_ref())?;
    let mut feed = input.feed(p.plan.input_pipe);
    let outcome = supervise::run(
        group,
        feed.as_mut(),
        &mut watcher,
        Options {
            stop,
            log: log.clone(),
            grace: STOP_GRACE,
            sink: None,
        },
    )?;
    Ok((outcome, watcher.hung))
}

/// Windows: the one cache domain of alike cores F355's boards run on, as
/// taskset does on Linux; set before the master's first instruction, so
/// the slave it starts inherits it.
#[cfg(windows)]
fn windows_cpus() -> Option<Vec<u32>> {
    let (all, core) =
        cpus::windows_cpus(&rea_launcher_native::group::logical_processor_information()?);
    cpus::uniform_cpus(&all, core.as_deref())
}

/// What the session knows about a game while it runs: the line that means
/// its boot hung, the line that says a stopping game has saved, and F355's
/// two boards ([`Plan::one_window`]): the game ends, politely, when either
/// goes, and only the master (which saves) is asked to stop.
struct GameWatch<'a> {
    plan: &'a Plan,
    started: Instant,
    hung: bool,
    saved: bool,
    window: WindowWatch,
    log: Log,
    /// The lines Flycast's Windows build sends ([`read_log`]).
    network: Option<Receiver<String>>,
}

impl<'a> GameWatch<'a> {
    fn new(plan: &'a Plan, log: Log, socket: Option<&UdpSocket>) -> Result<GameWatch<'a>> {
        Ok(GameWatch {
            plan,
            started: Instant::now(),
            hung: false,
            saved: false,
            window: WindowWatch::default(),
            log,
            network: socket.map(read_log).transpose()?,
        })
    }

    /// The lines Flycast's Windows build sent since the last look, into
    /// the session log and [`GameWatch::heard`].
    fn hear_network(&mut self) {
        let lines: Vec<String> = self.network.as_ref().map_or_else(Vec::new, |rx| {
            rx.try_iter().filter(|l| !l.is_empty()).collect()
        });
        for line in lines {
            say(&self.log, &line);
            self.heard(&line);
        }
    }

    /// One line of the game's log.
    fn heard(&mut self, line: &str) {
        let booting = self.started.elapsed() < BOOT_WINDOW;
        if booting && self.plan.boot_hang.is_some_and(|m| line.contains(m)) {
            self.hung = true;
        }
        if self.plan.stopped.is_some_and(|m| line.contains(m)) {
            self.saved = true;
        }
    }

    /// Why the game must stop now: its boot hung, or its window went.
    fn reason(&self) -> Option<String> {
        if self.hung {
            Some("the game's boards didn't link up at boot".into())
        } else if self.window.gone() {
            Some("the game's window closed".into())
        } else {
            None
        }
    }

    /// One look at the game's window (at most every 200 ms). Windows: the
    /// slave's window, the master's hidden; Linux: both boards running
    /// (the slave goes with its window, the master when gamescope's reaper
    /// ends it).
    fn look(&mut self, group: &Group) {
        if !self.plan.one_window {
            return;
        }
        #[cfg(windows)]
        let first = self.window.look(Instant::now(), || {
            let windows = group.windows();
            windows
                .iter()
                .filter(|w| w.pid == group.id() && w.visible)
                .for_each(|w| w.hide());
            windows
                .into_iter()
                .find(|w| w.pid != group.id() && w.visible && w.big)
        });
        #[cfg(target_os = "linux")]
        let first = self.window.look(Instant::now(), || {
            let b = boards(&group.members(), &self.plan.game.args);
            (b.master.is_some() && b.slave.is_some()).then_some(())
        });
        if let Some(_w) = first {
            #[cfg(windows)]
            _w.focus();
            say(&self.log, "# the game's window is open");
        }
    }
}

impl Watcher for GameWatch<'_> {
    fn line(&mut self, line: &str) {
        self.heard(line);
    }

    fn check(&mut self, group: &Group) -> Option<String> {
        self.hear_network();
        self.look(group);
        self.reason()
    }

    /// Linux, F355: the master board alone, which saves and then lets the
    /// slave go; stopping gamescope with it lets gamescope's reaper kill the
    /// master before it has saved. Otherwise the whole session (Windows:
    /// its started process's windows, Flycast saves then).
    fn ask_to_stop(&mut self, group: &Group) {
        // a "saved" line from before the stop doesn't count
        self.saved = false;
        #[cfg(target_os = "linux")]
        if self.plan.one_window
            && let Some(master) = boards(&group.members(), &self.plan.game.args).master
            && group.terminate_one(master)
        {
            return;
        }
        group.terminate();
    }

    /// Whether the process that saves the game may still be running: not
    /// once its saved line came; Linux, F355: while its master board runs
    /// (the slave alone would only sit on Flycast's error screen).
    fn saving(&mut self, group: &Group) -> bool {
        self.hear_network();
        #[cfg(target_os = "linux")]
        if self.plan.one_window
            && boards(&group.members(), &self.plan.game.args)
                .master
                .is_none()
        {
            return false;
        }
        let _ = group;
        !self.saved
    }

    /// F355 ended by itself (gamescope closed): its master board, off
    /// screen, still gets its time to save.
    fn saves_after_exit(&self) -> bool {
        self.plan.stopped.is_some()
    }
}

/// Which of a linked cabinet's boards are running (Linux).
#[cfg(target_os = "linux")]
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
struct Boards {
    /// The master: it reads the controls and saves the cabinet's memory
    /// when it quits.
    master: Option<u32>,
    /// The slave: it draws the game.
    slave: Option<u32>,
}

/// The session's Flycast boards among its `members`: the master is the
/// process whose arguments are exactly the session's `args` (gamescope and
/// bubblewrap carry them too, after their own), the slave the one Flycast
/// started with `naomi:BoardId=` (`launch::flycast_board`).
#[cfg(target_os = "linux")]
fn boards(members: &[Member], args: &[String]) -> Boards {
    let mut b = Boards::default();
    for m in members {
        match launch::flycast_board(&m.argv) {
            Board::Slave => b.slave = Some(m.pid),
            Board::Master if m.argv.get(1..) == Some(args) => b.master = Some(m.pid),
            Board::Master => {}
        }
    }
    b
}

/// Reads the lines Flycast sends to `socket` on a thread of its own, until
/// the receiver goes: each datagram is one log line, coloured for a
/// terminal (the colours are dropped). What an earlier try left unread is
/// dropped first, so its hang line can't stop this one.
fn read_log(socket: &UdpSocket) -> Result<Receiver<String>> {
    let socket = socket.try_clone()?;
    socket.set_nonblocking(true)?;
    let mut buf = vec![0u8; 65536];
    while socket.recv(&mut buf).is_ok() {}
    socket.set_nonblocking(false)?;
    socket.set_read_timeout(Some(Duration::from_millis(200)))?;
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        loop {
            let Ok(n) = socket.recv(&mut buf) else {
                // a timeout: is anyone still listening? (an empty line is no line)
                if tx.send(String::new()).is_err() {
                    return;
                }
                continue;
            };
            let text = strip_ansi(&String::from_utf8_lossy(&buf[..n]));
            for line in text.lines().filter(|l| !l.trim().is_empty()) {
                if tx.send(line.to_string()).is_err() {
                    return;
                }
            }
        }
    });
    Ok(rx)
}

/// The command the session starts: on Linux gamescope, then bubblewrap
/// with every library folder read-only (no loader can write to the
/// player's dumps), then the game on one cache domain when it wants one
/// (F355's boards); on Windows the game's own (the CPUs are set on the
/// process once started, [`pin_windows`]).
fn session_argv(plan: &Plan, libraries: &[PathBuf], data: &Path) -> Vec<String> {
    if Host::current() == Host::Windows {
        return std::iter::once(plan.game.program.to_string_lossy().into_owned())
            .chain(plan.game.args.iter().cloned())
            .collect();
    }
    let cpus = (plan.one_cache && which("taskset").is_some())
        .then(|| {
            let (all, core) = cpus::linux_cpus(Path::new("/sys"));
            cpus::uniform_cpus(&all, core.as_deref())
        })
        .flatten();
    let headless = plan.gamescope.iter().any(|a| a == "headless");
    let use_gamescope = headless || !rea_launcher::gamescope::in_gamescope();
    command_line_for(
        plan,
        libraries,
        data,
        which("bwrap").is_some(),
        cpus,
        use_gamescope,
    )
}

/// [`session_argv`] on Linux, with what this machine has decided: the
/// library read-only (each folder only if it is there), the data folder
/// writable again when a library holds it (`--library ~`).
#[cfg(all(test, unix))]
fn command_line(
    plan: &Plan,
    libraries: &[PathBuf],
    data: &Path,
    bwrap: bool,
    cpus: Option<Vec<u32>>,
) -> Vec<String> {
    command_line_for(plan, libraries, data, bwrap, cpus, true)
}

fn command_line_for(
    plan: &Plan,
    libraries: &[PathBuf],
    data: &Path,
    bwrap: bool,
    cpus: Option<Vec<u32>>,
    use_gamescope: bool,
) -> Vec<String> {
    CommandLine {
        gamescope: plan.gamescope.clone(),
        homes: None,
        read_only: bwrap.then(|| libraries.to_vec()),
        writable: vec![data.to_path_buf()],
        cpus: cpus.map(|set| cpus::taskset_list(&set)),
    }
    .argv_with_env(
        use_gamescope,
        &plan.game.env,
        &plan.game.program,
        &plan.game.args,
    )
}

#[cfg(test)]
mod watch_tests {
    use super::*;
    use sega_core::catalog::by_slug;
    use sega_core::launch::Components;

    fn f355_plan() -> Plan {
        let g = by_slug("f355").unwrap();
        let places = Places {
            game_dir: "/dump/f355".into(),
            runtime: "/d/runtimes/f355".into(),
            wal_root: "/d/wal".into(),
            wheel: None,
            direct_drive: false,
            bios: vec!["/bios/f355bios.zip".into()],
            log_port: Some(50123),
            wal_port: launch::WAL_PORT,
        };
        let c = Components {
            lindbergh: "/c/l".into(),
            wal: "/c/wal".into(),
            runner: "/c/r".into(),
            winetricks: "/c/w".into(),
            directx: "/c/dx".into(),
            flycast: "/c/fc".into(),
            xbased: "/c/xbased".into(),
            launcher: "/pkg/sega-launcher".into(),
        };
        launch::plan(
            g,
            &places,
            &c,
            &Settings::default(),
            "lo",
            true,
            Host::current(),
        )
        .unwrap()
    }

    fn log_in(dir: &Path) -> Log {
        Arc::new(Mutex::new(fs::File::create(dir.join("s.log")).unwrap()))
    }

    /// A sink that says when it is closed.
    struct Probe(Arc<AtomicBool>);

    impl std::io::Write for Probe {
        fn write(&mut self, b: &[u8]) -> std::io::Result<usize> {
            Ok(b.len())
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }

    impl Drop for Probe {
        fn drop(&mut self) {
            self.0.store(true, Ordering::SeqCst);
        }
    }

    #[test]
    fn without_input_the_loaders_input_stays_open_until_the_stop() {
        let closed = Arc::new(AtomicBool::new(false));
        let mut feed = Input::None.feed(Some(StickLayout::Sequential));
        feed.attach(Some(Box::new(Probe(Arc::clone(&closed)))));
        feed.tick(Duration::from_secs(5));
        assert!(
            !closed.load(Ordering::SeqCst),
            "closing it quits the loader"
        );
        feed.detach();
        assert!(closed.load(Ordering::SeqCst));
    }

    #[test]
    fn a_game_that_ended_by_itself_at_once_didnt_start_and_says_why() {
        #[cfg(unix)]
        use std::os::unix::process::ExitStatusExt;
        #[cfg(windows)]
        use std::os::windows::process::ExitStatusExt;
        let outcome = |secs, ended| Outcome {
            status: std::process::ExitStatus::from_raw(1),
            ran: Duration::from_secs(secs),
            ended,
            leftovers: 0,
        };
        let log = "# arcade-launcher run\nerror: payload missing\n";
        let why = didnt_start(&outcome(2, supervise::Ended::Itself), log).unwrap();
        assert!(why.contains("closed by itself 2 s after starting"), "{why}");
        assert!(why.contains("error: payload missing"), "{why}");
        assert_eq!(
            didnt_start(&outcome(600, supervise::Ended::Itself), log),
            None
        );
        assert_eq!(
            didnt_start(&outcome(2, supervise::Ended::Stopped), log),
            None
        );
    }

    #[test]
    fn a_hung_boot_stops_the_try_and_a_saved_line_ends_the_wait() {
        let dir = tempfile::tempdir().unwrap();
        let plan = f355_plan();
        let mut w = GameWatch::new(&plan, log_in(dir.path()), None).unwrap();
        w.heard("00:00:000 N[BOOT]: Game ID is [F355]");
        assert_eq!(w.reason(), None);
        w.heard("00:50:954 W[INTERPRETER]: TRAP #50");
        assert!(w.hung);
        assert_eq!(
            w.reason().as_deref(),
            Some("the game's boards didn't link up at boot")
        );
        w.heard("01:10:000 N[NAOMI]: Slave exiting");
        assert!(w.saved);
        // a game that hangs nothing and saves nothing
        let other = Plan {
            boot_hang: None,
            stopped: None,
            ..plan.clone()
        };
        let mut w = GameWatch::new(&other, log_in(dir.path()), None).unwrap();
        w.heard("TRAP #50 Slave exiting");
        assert!(!w.hung && !w.saved);
    }

    #[test]
    #[cfg(target_os = "linux")]
    fn the_boards_are_found_by_their_arguments_never_by_name_alone() {
        let args = vec!["/d/runtimes/f355/f355twn2.zip".to_string()];
        let member = |pid, argv: &[&str]| Member {
            pid,
            argv: argv.iter().map(|a| a.to_string()).collect(),
        };
        let members = [
            member(
                10,
                &[
                    "gamescope",
                    "-w",
                    "640",
                    "--",
                    "/pkg/sega-launcher",
                    &args[0],
                ],
            ),
            member(11, &["/pkg/sega-launcher", &args[0]]),
            member(
                12,
                &["/pkg/sega-launcher", "-config", "naomi:BoardId=1", &args[0]],
            ),
            // another Flycast the player started: not the session's master
            member(13, &["flycast", "/other/f355twn2.zip"]),
        ];
        assert_eq!(
            boards(&members, &args),
            Boards {
                master: Some(11),
                slave: Some(12)
            }
        );
        assert_eq!(boards(&members[..1], &args), Boards::default());
    }

    #[test]
    fn the_session_reads_the_hang_from_flycasts_network_log() {
        let dir = tempfile::tempdir().unwrap();
        let socket = UdpSocket::bind(("127.0.0.1", 0)).unwrap();
        let board = UdpSocket::bind(("127.0.0.1", 0)).unwrap();
        board.connect(socket.local_addr().unwrap()).unwrap();
        // the try before left a line unread: not this try's
        board
            .send(b"00:00:000 left over from the last try\n")
            .unwrap();
        std::thread::sleep(Duration::from_millis(100));
        let plan = f355_plan();
        let log = log_in(dir.path());
        let mut w = GameWatch::new(&plan, log, Some(&socket)).unwrap();
        // what a Flycast board sends: one coloured line per datagram
        board
            .send(b"\x1b[92m00:00:000 N[BOOT]: Game ID is [F355]\n\x1b[0m")
            .unwrap();
        board
            .send(b"\x1b[93m00:50:954 W[INTERPRETER]: TRAP #50\n\x1b[0m")
            .unwrap();
        board
            .send(b"\x1b[92m01:10:000 N[NAOMI]: Slave exiting\n\x1b[0m")
            .unwrap();
        let until = Instant::now() + Duration::from_secs(5);
        while !(w.hung && w.saved) && Instant::now() < until {
            w.hear_network();
            std::thread::sleep(Duration::from_millis(10));
        }
        assert!(w.hung && w.saved);
        let text = fs::read_to_string(dir.path().join("s.log")).unwrap();
        assert!(
            text.contains("00:00:000 N[BOOT]: Game ID is [F355]\n"),
            "{text}"
        );
        assert!(
            !text.contains('\x1b') && !text.contains("left over"),
            "{text}"
        );
        assert!(!text.contains("\n\n"), "no empty lines: {text}");
    }

    #[test]
    fn xbased_prepare_needs_no_bios_writes_ini_and_cleans_legacy_fatx_image() {
        use rea_launcher::library::Found;
        let t = tempfile::tempdir().unwrap();
        let hub_paths = HubPaths {
            data: t.path().join("data"),
            components: t.path().join("components"),
            dev_assets: None,
        };
        let g = by_slug("or2sp").unwrap();
        let xbased_bin = if Host::current() == Host::Windows {
            hub_paths.components.join("xbased").join(XBASED_EXE)
        } else {
            hub_paths.components.join("xbased").join(XBASED_PROGRAM)
        };
        assert!(check_components(g, &hub_paths).is_err());
        fs::create_dir_all(xbased_bin.parent().unwrap()).unwrap();
        fs::write(&xbased_bin, b"stub").unwrap();
        assert!(check_components(g, &hub_paths).is_ok());

        let or2sdx = by_slug("or2sdx").unwrap();
        let lind = hub_paths.components.join("lindbergh");
        fs::create_dir_all(&lind).unwrap();
        for f in ["lindbergh", "lindbergh.so"] {
            fs::write(lind.join(f), b"stub").unwrap();
        }
        assert!(
            check_components(or2sdx, &hub_paths).is_err(),
            "incomplete lindbergh folder missing libssl.so.0.9.7 must be rejected"
        );
        for f in LINDBERGH_FILES {
            fs::write(lind.join(f), b"stub").unwrap();
        }
        assert!(check_components(or2sdx, &hub_paths).is_ok());

        let dump = t.path().join("dump/or2sp");
        fs::create_dir_all(&dump).unwrap();
        fs::write(dump.join("outrun2.xbe"), b"xbe").unwrap();
        let entry = Entry {
            dir: dump.clone(),
            file: dump.join("outrun2.xbe"),
            found: Found::Known {
                game: g,
                edition: &g.editions[0],
            },
        };

        // Pre-populate a legacy v0.8.x FATX image and a player save backup.
        let rt = hub_paths.runtime("or2sp");
        fs::create_dir_all(&rt).unwrap();
        let legacy_fatx = rt.join("or2sp.bin");
        fs::write(&legacy_fatx, b"old-fatx-image").unwrap();
        let saves = sega_core::saves::dir(&hub_paths.data, "or2sp");
        fs::create_dir_all(saves.join("chihiro")).unwrap();
        fs::write(
            saves.join("chihiro/SBJE OutRun2 Special Tours.nv"),
            b"freeplay-nvram",
        )
        .unwrap();

        let prepared = prepare(
            &hub_paths,
            None,
            g,
            &entry,
            &Settings::default(),
            Display::Headless,
        )
        .unwrap();
        assert!(!legacy_fatx.exists(), "legacy FATX image reclaimed");
        assert!(prepared.runtime.join("xbased/xbased.ini").is_file());
        assert_eq!(
            fs::read(
                prepared
                    .runtime
                    .join("xbased/hdd/chihiro/SBJE OutRun2 Special Tours.nv")
            )
            .unwrap(),
            b"freeplay-nvram"
        );
        assert_eq!(prepared.plan.input_pipe, Some(StickLayout::Chihiro));
    }
}

// the Linux command line (gamescope, bubblewrap)
#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use sega_core::catalog::{GameId, game};
    use sega_core::launch::Components;

    #[test]
    fn the_library_is_bound_read_only_around_the_game() {
        let places = Places {
            game_dir: "/dump/src".into(),
            runtime: "/d/rt/src".into(),
            wal_root: "/d/wal".into(),
            wheel: None,
            direct_drive: false,
            bios: vec![],
            log_port: None,
            wal_port: launch::WAL_PORT,
        };
        let c = Components {
            lindbergh: "/c/l".into(),
            wal: "/c/wal".into(),
            runner: "/c/r".into(),
            winetricks: "/c/w".into(),
            directx: "/c/dx".into(),
            flycast: "/c/fc".into(),
            xbased: "/c/xbased".into(),
            launcher: "/pkg/sega-launcher".into(),
        };
        let g = game(GameId::RacingClassic);
        let plan_with =
            |s: &Settings| launch::plan(g, &places, &c, s, "eth0", true, Host::Linux).unwrap();
        let plan = plan_with(&Settings::default());
        let v = command_line(
            &plan,
            &["/lib".into(), "/more".into()],
            Path::new("/d"),
            true,
            None,
        );
        let s = v.join(" ");
        assert!(s.starts_with("gamescope -w 1280 -h 720 "), "{s}");
        assert!(s.contains(" -- env ENABLE_GAMESCOPE_WSI=0 DISABLE_GAMESCOPE_WSI=1 bwrap --dev-bind / / --ro-bind-try /lib /lib --ro-bind-try /more /more --setenv W_CACHE /c/dx /c/wal/arcade-launcher run "), "{s}");
        // `--library ~`: the data folder inside it is bound back writable
        let home = command_line(
            &plan,
            &["/home/p".into()],
            Path::new("/home/p/.local/share/rea-sega"),
            true,
            None,
        )
        .join(" ");
        assert!(
            home.contains("--ro-bind-try /home/p /home/p --bind /home/p/.local/share/rea-sega /home/p/.local/share/rea-sega "),
            "{home}"
        );
        let plain = command_line(&plan, &["/lib".into()], Path::new("/d"), false, None);
        assert!(!plain.join(" ").contains("bwrap"));
        // F355's boards on one cache domain
        let pinned =
            command_line(&plan, &[], Path::new("/d"), false, Some(vec![8, 9, 10, 11])).join(" ");
        assert!(
            pinned.contains(
                " -- env ENABLE_GAMESCOPE_WSI=0 DISABLE_GAMESCOPE_WSI=1 W_CACHE=/c/dx taskset -c 8,9,10,11 /c/wal/arcade-launcher run "
            ),
            "{pinned}"
        );
        // already inside Steam Gaming Mode / outer gamescope: skip nested gamescope while keeping NO_WSI
        let nested =
            command_line_for(&plan, &["/lib".into()], Path::new("/d"), true, None, false).join(" ");
        assert!(
            nested.starts_with(
                "env ENABLE_GAMESCOPE_WSI=0 DISABLE_GAMESCOPE_WSI=1 bwrap --dev-bind / / "
            ),
            "{nested}"
        );
        assert!(!nested.contains("gamescope "), "{nested}");
    }

    /// The full Linux command line of every game, windowed and headless,
    /// with and without bubblewrap and pinned CPUs.
    #[test]
    fn every_games_command_line() {
        let c = Components {
            lindbergh: "/c/lindbergh".into(),
            wal: "/c/wal".into(),
            runner: "/c/runner".into(),
            winetricks: "/c/winetricks".into(),
            directx: "/c/directx".into(),
            flycast: "/c/flycast".into(),
            xbased: "/c/xbased".into(),
            launcher: "/pkg/sega-launcher".into(),
        };
        let libraries = ["/games".into(), "/more games".into()];
        let mut out = String::new();
        for g in sega_core::catalog::GAMES {
            let places = Places {
                game_dir: PathBuf::from("/games").join(g.slug),
                runtime: PathBuf::from("/d/runtimes").join(g.slug),
                wal_root: "/d/wal".into(),
                wheel: None,
                direct_drive: false,
                bios: vec![],
                log_port: None,
                wal_port: launch::WAL_PORT,
            };
            for headless in [false, true] {
                let s = Settings::default();
                let plan = match launch::plan(g, &places, &c, &s, "eth0", headless, Host::Linux) {
                    Ok(plan) => plan,
                    Err(e) => {
                        out.push_str(&format!("== {}: {e}\n", g.slug));
                        break;
                    }
                };
                for (bwrap, set) in [(false, None), (true, Some(vec![8, 9, 10, 11]))] {
                    let shown = set.as_deref().map(cpus::taskset_list);
                    out.push_str(&format!(
                        "== {} headless {headless} bwrap {bwrap} cpus {shown:?}\n{:?}\n",
                        g.slug,
                        command_line(&plan, &libraries, Path::new("/d"), bwrap, set)
                    ));
                }
            }
        }
        rea_launcher::snapshot!("command-lines.txt", out);
    }

    #[test]
    fn stale_subst_target_matches_only_launcher_data_dir() {
        let data = Path::new(r"C:\Users\p\AppData\Local\rea-sega");
        assert_eq!(
            stale_subst_target(
                r"\??\C:\Users\p\AppData\Local\rea-sega\runtimes\src\Y",
                data
            ),
            Some(r"C:\Users\p\AppData\Local\rea-sega\runtimes\src\Y")
        );
        assert_eq!(stale_subst_target(r"\Device\HarddiskVolume2", data), None);
        assert_eq!(
            stale_subst_target(r"\??\C:\Users\p\AppData\Local\rea-sega-other\Y", data),
            None
        );
    }

    #[test]
    fn prepend_path_puts_bundled_components_bin_first() {
        let bin = Path::new("/pkg/components/bin");
        let existing = std::env::join_paths(["/usr/local/bin", "/usr/bin"]).unwrap();
        let joined = prepend_path(bin, Some(&existing)).unwrap();
        let split: Vec<PathBuf> = std::env::split_paths(&joined).collect();
        assert_eq!(
            split,
            [
                PathBuf::from("/pkg/components/bin"),
                PathBuf::from("/usr/local/bin"),
                PathBuf::from("/usr/bin"),
            ]
        );
        let only = prepend_path(bin, None).unwrap();
        let split_only: Vec<PathBuf> = std::env::split_paths(&only).collect();
        assert_eq!(split_only, [PathBuf::from("/pkg/components/bin")]);
    }
}
