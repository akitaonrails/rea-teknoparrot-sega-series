//! What to write and what to run for a game, as plain data.
//!
//! [`plan`] turns a game, its folders and the settings into the files the
//! launcher writes and the process it starts, so tests can check the whole
//! wiring (setting → file / argument / environment) without starting
//! anything. Every value here was seen to work in docs/RUNTIME_NOTES.md.

use std::path::{Path, PathBuf};

use crate::catalog::{Game, GameId, Host, Route};
use crate::input::StickLayout;
use rea_launcher::gamescope::{Crt, Picture, Size, Upscaler, fit};
use rea_launcher::hub::wheel_map::{self, EmuWheel};

use crate::settings::Settings;

/// A process to start.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Command {
    pub program: PathBuf,
    pub args: Vec<String>,
    pub env: Vec<(String, String)>,
    pub cwd: PathBuf,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Plan {
    /// Files written (replaced) before every launch.
    pub files: Vec<(PathBuf, String)>,
    /// Symlinks made before every launch (`at` → `target`).
    pub links: Vec<(PathBuf, PathBuf)>,
    pub game: Command,
    /// Arguments for gamescope, which wraps the game.
    pub gamescope: Vec<String>,
    /// The launcher feeds the game's input through the loader's stdin.
    pub input_pipe: Option<StickLayout>,
    /// The size the game draws at.
    pub game_size: Size,
    /// A line in the game's output that means its boot hung: the session
    /// starts the game again.
    pub boot_hang: Option<&'static str>,
    /// Run the game on one cache domain of alike cores
    /// (`rea_launcher::cpus::uniform_cpus`).
    pub one_cache: bool,
    /// A line in the game's output that means, once a stop was asked for,
    /// that the game has saved and what's left can be ended.
    pub stopped: Option<&'static str>,
    /// The game's picture comes from a second process the started one
    /// launches (F355's slave board), while the started one (the master
    /// board) runs without a screen of its own and would wait for the other
    /// forever. The session ends the game, politely, when the second one
    /// goes (its window closed, or gamescope with it). On Windows it also
    /// hides the master's window and gives the slave's the focus.
    pub one_window: bool,
}

/// The launcher's own components (built or downloaded on request).
#[derive(Debug, Clone)]
pub struct Components {
    /// lindbergh-loader's build: `lindbergh`, `lindbergh.so`, its 32-bit libraries.
    pub lindbergh: PathBuf,
    /// windowsarcadeloader: `arcade-launcher`, `payloads/`, `systemprofiles/`.
    pub wal: PathBuf,
    /// The Wine runner windowsarcadeloader runs games with (`bin/wine`).
    pub runner: PathBuf,
    /// The winetricks script windowsarcadeloader installs native XAudio with
    /// (looked for beside the runner, else on PATH).
    pub winetricks: PathBuf,
    /// winetricks' download cache with Microsoft's DirectX June 2010
    /// redistributable in it ([`DIRECTX_REDIST`]), so the XACT install
    /// needs no network (Linux).
    pub directx: PathBuf,
    /// Flycast: on Linux its AppImage unpacked ([`FLYCAST_PROGRAM`] and the
    /// libraries beside it), on Windows its one program ([`FLYCAST_EXE`]).
    pub flycast: PathBuf,
    /// xbased (`crazyriddler/xbased`): [`XBASED_PROGRAM`] on Linux,
    /// [`XBASED_EXE`] on Windows, with its shaders, mods, cheats and fonts.
    pub xbased: PathBuf,
    /// This launcher's own program: Flycast starts each NAOMI board through
    /// it ([`flycast_board`]).
    pub launcher: PathBuf,
}

/// Flycast's program inside [`Components::flycast`].
pub const FLYCAST_PROGRAM: &str = "usr/bin/flycast";

/// Flycast's Windows program inside [`Components::flycast`]. It keeps its
/// settings beside itself (`emu.cfg`, `data/`), so each game's runtime
/// gets its own copy.
pub const FLYCAST_EXE: &str = "flycast.exe";

/// xbased's program inside [`Components::xbased`] on Linux.
pub const XBASED_PROGRAM: &str = "xbased";

/// xbased's program inside [`Components::xbased`] on Windows.
pub const XBASED_EXE: &str = "xbased.exe";

/// The variable that makes the launcher's program start a Flycast board
/// (its value: Flycast's program) instead of the launcher.
pub const FLYCAST_ENV: &str = "SEGA_FLYCAST";

/// What Flycast prints when F355's linked boards fail to find each other at
/// boot (flycast#1909, #1630: the game then waits forever at "being
/// named..."); the session starts the game again.
pub const FLYCAST_BOOT_HANG: &str = "TRAP #50";

/// What F355's slave board prints once its master has quit. The master
/// saves the cabinet's memory (records, operator settings) when it stops,
/// before it lets the slave go; the slave then stays on Flycast's error
/// screen, so the session ends it at this line instead of waiting.
pub const FLYCAST_SAVED: &str = "Slave exiting";

/// The DirectX redistributable inside [`Components::directx`], where
/// winetricks' `xact` verb looks for it (`<W_CACHE>/directx9/`).
pub const DIRECTX_REDIST: &str = "directx9/directx_Jun2010_redist.exe";

/// Where the launcher keeps per-game state.
#[derive(Debug, Clone)]
pub struct Places {
    /// The player's read-only game folder (`Entry::dir`), opened directly by xbased.
    pub game_dir: PathBuf,
    /// The game's runtime folder.
    pub runtime: PathBuf,
    /// windowsarcadeloader's root (shared by every Windows game: prefix, links).
    pub wal_root: PathBuf,
    /// The player's wheel with its calibration (`wheel.ini`), for the
    /// emulators that read it themselves: lindbergh-loader and Flycast.
    pub wheel: Option<EmuWheel>,
    /// That wheel is a direct-drive base: an unset force feedback strength
    /// is then half the game's ([`Settings::ffb_percent`]).
    pub direct_drive: bool,
    /// The board BIOS files the player's BIOS folder holds for this game
    /// (F355's `f355bios.zip`), linked where the emulator reads them.
    pub bios: Vec<PathBuf>,
    /// Windows: the local UDP port the session reads Flycast's log on
    /// (its `LogServer`; the Windows build has no output to read).
    pub log_port: Option<u16>,
    /// windowsarcadeloader's first port this start
    /// (`rea_launcher::wal::free_port_block(WAL_PORT)`).
    pub wal_port: u16,
}

/// Where the free block of windowsarcadeloader's ports is looked for
/// from: above the blocks the Initial D and Nintendo launchers try (from
/// 33700 and 33790), so two hubs' games never start on the same ports.
pub const WAL_PORT: u16 = 38000;

/// The size the game draws at: the setting, within what the game can do.
/// SEGA Rally 3 draws at 1280x720 (the cabinet's) or 1920x1080
/// (windowsarcadeloader's `WAL_EUROPAR_RESOLUTION`), nothing else;
/// Daytona Championship USA always at its own 1920x1080; the 4:3 NAOMI and
/// Chihiro cabinets scale cleanly inside the requested size in 4:3.
pub fn game_size(game: &Game, s: &Settings) -> Size {
    let want = s.render.unwrap_or(game.native);
    match game.id {
        GameId::SegaRally3 if want.h >= 1080 => Size::new(1920, 1080),
        GameId::SegaRally3 => Size::new(1280, 720),
        // its profile has no resolution setting: the game's own 1920x1080
        GameId::Daytona => game.native,
        GameId::F355Challenge2 | GameId::OutRun2Sp | GameId::CrazyTaxi => fit(game.native, want),
        _ => want,
    }
}

/// lindbergh-loader's `lindbergh.ini`. OutRun 2 SP SDX stops at its
/// cabinet check (drive board, motion tower) about 23 s in unless
/// `SKIP_OUTRUN_CABINET_CHECK` is on (docs/RUNTIME_NOTES.md).
pub fn lindbergh_ini(size: Size, nic: &str) -> String {
    format!(
        "# Written by the launcher before every start.\n\
         [Display]\nWIDTH = {w}\nHEIGHT = {h}\nBOOST_RENDER_RES = true\nFULLSCREEN = true\n\
         KEEP_ASPECT_RATIO = true\nHIDE_CURSOR = true\nBORDER_ENABLED = false\n\
         [Input]\nINPUT_MODE = 0\n\
         [Emulation]\nREGION = EX\nFREEPLAY = true\nEMULATE_JVS = true\nEMULATE_DRIVEBOARD = AUTO\n\
         EMULATE_MOTIONBOARD = AUTO\n\
         [GameSpecific]\nSKIP_OUTRUN_CABINET_CHECK = true\n\
         [System]\nDEBUG_MSGS = false\n\
         [Paths]\nSRAM_PATH = \"sram.bin\"\nEEPROM_PATH = \"eeprom.bin\"\n\
         [Graphics]\nGPU_VENDOR = 0\nFPS_LIMITER_ENABLED = true\nFPS_TARGET = 60.0\n\
         [Network]\nNIC_NAME = \"{nic}\"\n",
        w = size.w,
        h = size.h
    )
}

/// lindbergh-loader's `controls.ini`: the launcher's pad layout for SDL game
/// controllers, the keyboard as a fallback, and the player's wheel when one
/// was found (OutRun 2 SP SDX's drive board force feedback then goes to it).
pub fn lindbergh_controls(wheel: Option<&EmuWheel>) -> String {
    let axis = |p: Option<rea_launcher::wheel::PedalAxis>| {
        p.map(|p| format!(", {}", wheel_map::lindbergh_axis(0, p)))
            .unwrap_or_default()
    };
    let button = |b: Option<usize>| b.map(|b| format!(", JOY0_BUTTON_{b}")).unwrap_or_default();
    let (steer, gas, brake, up, down, guids) = match wheel {
        Some(w) => (
            format!(", JOY0_AXIS_{}", w.steer_axis),
            axis(w.gas),
            axis(w.brake),
            button(w.gear_up),
            button(w.gear_down),
            format!("[ControllerGUIDs]\nP1_GUID = {}\n", w.guid),
        ),
        None => Default::default(),
    };
    format!(
        "# Written by the launcher before every start.\n\
         {guids}\
         [Common]\n\
         Test = KEY_T\n\
         P1_Coin = KEY_5, GC0_BUTTON_BACK\n\
         P1_Start = KEY_1, GC0_BUTTON_START, GC0_BUTTON_A\n\
         P1_Service = KEY_S\n\
         [Driving]\n\
         P1_Steer_Left = KEY_Left\n\
         P1_Steer_Right = KEY_Right\n\
         P1_Gas_Digital = KEY_Up\n\
         P1_Brake_Digital = KEY_Down\n\
         ViewChange = KEY_V, GC0_BUTTON_Y\n\
         MusicChange = KEY_M, GC0_BUTTON_X\n\
         GearUp = KEY_A, GC0_BUTTON_RIGHTSHOULDER{up}\n\
         GearDown = KEY_Z, GC0_BUTTON_LEFTSHOULDER{down}\n\
         P1_Steer = GC0_AXIS_LEFTX{steer}\n\
         P1_Gas = GC0_AXIS_RIGHTTRIGGER{gas}\n\
         P1_Brake = GC0_AXIS_LEFTTRIGGER{brake}\n"
    )
}

/// windowsarcadeloader's switch for its fake DirectInput without devices
/// (`payload-common`'s `dinput.rs`).
pub const DINPUT_DISABLE: &str = "WAL_DINPUT_DISABLE";

/// The profile layer the launcher gives windowsarcadeloader for one game:
/// the runner, a prefix with native XACT (the RingEdge games' sound thread
/// crashes on Wine's own), no ReShade or gamescope of its own (the launcher
/// wraps the game), the render size, and for RingEdge the fake DirectInput
/// ([`DINPUT_DISABLE`]). The force feedback leaves the
/// payload at the game's own strength (`_FFB` 100): the input thread scales
/// its `out` lines by the player's strength once (`input::tuning`), and a
/// second scaling here made 50 % a quarter (rea-teknoparrot-sega-series#6).
pub fn wal_layer(game: &Game, size: Size, port: u16) -> String {
    let ffb = 100;
    let mut env = vec![("WAL_WINDOW_CLOSE", "1".to_string())];
    match game.route {
        Route::Wal {
            system: "ringedge", ..
        } => {
            env.push(("WAL_RINGEDGE_GL_SCALE", format!("{}x{}", size.w, size.h)));
            // SEGA Racing Classic reads its cabinet through the payload's JVS
            // board only. windowsarcadeloader's fake DirectInput (no devices)
            // keeps d1a.exe's own DirectInput8Create from also reading the PC's
            // keyboard, mouse and pads, such as the layout Steam Input sends
            // while the window has focus (rea-teknoparrot-initial-d-series#32).
            // SEGA Rally 3's profile sets it itself; Daytona's I/O board *is* a
            // DirectInput device (WAL_DINPUT_WHEEL), so it keeps its DirectInput.
            env.push((DINPUT_DISABLE, "1".into()));
        }
        Route::Wal {
            system: "europar", ..
        } => {
            env.push(("WAL_EUROPAR_RESOLUTION", format!("{}x{}", size.w, size.h)));
            // free play: the cabinet's operator setting, as on the other games
            env.push(("WAL_EUROPAR_FREEPLAY", "1".into()));
            env.push(("WAL_EUROPAR_FFB", ffb.to_string()));
        }
        Route::Wal {
            system: "segashell",
            ..
        } => env.push(("WAL_SEGASHELL_FFB", ffb.to_string())),
        _ => {}
    }
    let mut out = String::from(
        "# Written by the launcher before every start.\n\
         runner: runner\nprefix: wine-prefix/sega\nprefix_tricks: [xact]\nreshade: false\n\
         gamescope:\n  enabled: false\n",
    );
    out.push_str(&format!("port: {port}\n"));
    if !env.is_empty() {
        out.push_str("env:\n");
        for (k, v) in env {
            out.push_str(&format!("  {k}: \"{v}\"\n"));
        }
    }
    out
}

/// One BIOS file a game needs from the player's BIOS folder, with accepted
/// filenames (MAME and EmuDeck spellings).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BiosSpec {
    pub key: &'static str,
    pub names: &'static [&'static str],
    pub optional: bool,
}

const F355_BIOS: &[BiosSpec] = &[BiosSpec {
    key: "f355bios",
    names: &["f355bios.zip"],
    optional: false,
}];

/// The BIOS files a game needs from the player's BIOS folder.
pub fn bios_specs(game: &Game) -> &'static [BiosSpec] {
    match game.route {
        Route::Flycast { .. } => F355_BIOS,
        _ => &[],
    }
}

/// Where a BIOS file is looked for, in order: the BIOS folder, the board
/// folders EmuDeck and MAME front ends keep inside it, then the game's own
/// folder and the folder holding it.
pub fn bios_places(bios: Option<&Path>, game_dir: &Path) -> Vec<PathBuf> {
    let mut v = Vec::new();
    if let Some(b) = bios {
        v.push(b.to_path_buf());
        for sub in ["dc", "naomi", "chihiro"] {
            v.push(b.join(sub));
        }
    }
    v.push(game_dir.to_path_buf());
    v.extend(game_dir.parent().map(Path::to_path_buf));
    v
}

/// Which NAOMI board a Flycast command line starts. Flycast runs a linked
/// cabinet as one process per board: the master starts each slave by
/// running its own program (`argv[0]`) again with
/// `-config naomi:BoardId=<n>`, and the slave finds the master by its
/// parent's process id.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Board {
    Master,
    Slave,
}

pub fn flycast_board(args: &[String]) -> Board {
    if args.iter().any(|a| a.starts_with("naomi:BoardId=")) {
        Board::Slave
    } else {
        Board::Master
    }
}

/// The environment each board runs with. In F355 Challenge Twin the slave
/// board draws the game and the master shows only the BIOS's screens, so
/// the master runs off screen (still reading the controls) and the slave
/// gets the session's one window (docs/RUNTIME_NOTES.md).
pub fn board_env(board: Board) -> &'static [(&'static str, &'static str)] {
    match board {
        Board::Master => &[
            ("SDL_VIDEODRIVER", "offscreen"),
            ("SDL_JOYSTICK_ALLOW_BACKGROUND_EVENTS", "1"),
        ],
        Board::Slave => &[("SDL_VIDEODRIVER", "x11")],
    }
}

/// Flycast's `emu.cfg`: the render height and the window the slave board
/// opens. On Linux gamescope scales a plain window to the screen; on
/// Windows the window covers the screen itself when `fullscreen` (Flycast's
/// borderless desktop size), and each board sends its log to `log_port`.
pub fn flycast_cfg(size: Size, fullscreen: bool, log_port: Option<u16>) -> String {
    let af = if size.h > 480 {
        "rend.AnisotropicFiltering = 16\n"
    } else {
        ""
    };
    let mut s = format!(
        "# Written by the launcher before every start.\n\
         [config]\nrend.Resolution = {h}\n{af}\
         [window]\nfullscreen = {f}\nmaximized = no\nwidth = {w}\nheight = {h}\n",
        w = size.w,
        h = size.h,
        f = if fullscreen { "yes" } else { "no" },
    );
    if let Some(port) = log_port {
        s.push_str(&format!(
            "[log]\nLogToConsole = no\nLogToFile = no\nLogServer = 127.0.0.1:{port}\n"
        ));
    }
    s
}

/// xbased's `xbased.ini` for a Sega Chihiro game (`crazyriddler/xbased`),
/// written whole before every start: internal render scale from `size`,
/// single-window presentation (`frame=0`), 4:3 cabinet aspect, DIMM RAM
/// loading speed (`devtime=0`), and offline network (`net=off`). Controls
/// and motor-board force feedback flow over `--input-pipe`.
pub fn xbased_ini(size: Size, fullscreen: bool, s: &Settings) -> String {
    let scale = size.h.div_ceil(480).clamp(1, 8);
    let upscale = match s.upscaler {
        Upscaler::Fsr | Upscaler::Nis => "fsr",
        _ => "bilinear",
    };
    let aniso = if scale > 1 { "aniso=16\n" } else { "" };
    format!(
        "# Written by the launcher before every start.\n\
         fullscreen={f}\nframe=0\naspect=4:3\nscale={scale}\nupscale={upscale}\n\
         {aniso}devtime=0\nnet=off\n",
        f = u8::from(fullscreen),
    )
}

/// Updates `key=value` entries inside `[section]` of an INI file, keeping
/// comments, line endings and all other sections and keys intact. Missing
/// keys are appended to `[section]` (which is created at the end if absent).
pub fn patch_ini_section(text: &str, section: &str, updates: &[(&str, String)]) -> String {
    let eol = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let mut out: Vec<String> = Vec::new();
    let mut done = vec![false; updates.len()];
    let mut in_section = false;
    let mut saw_section = false;

    let flush_missing = |out: &mut Vec<String>, done: &mut [bool]| {
        for (i, (k, v)) in updates.iter().enumerate() {
            if !done[i] {
                out.push(format!("{k}={v}"));
                done[i] = true;
            }
        }
    };

    for raw in text.lines() {
        let line = raw.strip_suffix('\r').unwrap_or(raw);
        let trimmed = line.trim();
        if trimmed.starts_with('[') && trimmed.ends_with(']') {
            if in_section {
                flush_missing(&mut out, &mut done);
            }
            let name = trimmed[1..trimmed.len() - 1].trim();
            in_section = name.eq_ignore_ascii_case(section);
            if in_section {
                saw_section = true;
            }
            out.push(line.to_string());
            continue;
        }
        if in_section
            && !trimmed.starts_with(';')
            && !trimmed.starts_with('#')
            && let Some((k, _)) = line.split_once('=')
        {
            let k_trim = k.trim();
            if let Some(pos) = updates
                .iter()
                .position(|(want, _)| want.eq_ignore_ascii_case(k_trim))
            {
                if !done[pos] {
                    out.push(format!("{}={}", updates[pos].0, updates[pos].1));
                    done[pos] = true;
                }
                continue;
            }
        }
        out.push(line.to_string());
    }

    if in_section {
        flush_missing(&mut out, &mut done);
    } else if !saw_section {
        if !out.is_empty() && !out.last().is_some_and(|l| l.is_empty()) {
            out.push(String::new());
        }
        out.push(format!("[{section}]"));
        flush_missing(&mut out, &mut done);
    }

    let mut joined = out.join(eol);
    if !joined.is_empty() {
        joined.push_str(eol);
    }
    joined
}

/// Patches Daytona Championship USA's runtime `Sega/ShellData/ShellData.ini`
/// and `Sega/ShellData/GameSettings.ini` for single-player (`lan_cabinets = 1`)
/// or linked LAN play (`lan_cabinets = 2..=8`, `cabinet_id = 1..=lan_cabinets`,
/// rea-teknoparrot-sega-series#16).
pub fn patch_daytona_lan_ini(
    shell_data: &str,
    game_settings: &str,
    s: &Settings,
) -> (String, String) {
    let total = s.lan_cabinets.clamp(1, 8);
    let enabled = u8::from(total > 1);
    let id = if total > 1 {
        s.cabinet_id.clamp(1, total)
    } else {
        1
    };
    let shell_out = patch_ini_section(
        shell_data,
        "Network",
        &[
            ("Enabled", enabled.to_string()),
            ("CabinetID", id.to_string()),
            ("NumCabinets", total.to_string()),
        ],
    );
    let game_out = patch_ini_section(
        game_settings,
        "GameSettings",
        &[("TOTAL CABINETS", total.to_string())],
    );
    (shell_out, game_out)
}

/// Why a game can't be planned yet (a route still being brought up).
pub type NotYet = String;

pub fn plan(
    game: &Game,
    places: &Places,
    c: &Components,
    s: &Settings,
    nic: &str,
    headless: bool,
    host: Host,
) -> Result<Plan, NotYet> {
    let size = game_size(game, s);
    let rt = &places.runtime;
    let mut files = Vec::new();
    let mut links = Vec::new();
    let mut input_pipe = None;
    let game_cmd = match game.route {
        Route::Lindbergh => {
            files.push((rt.join("lindbergh.ini"), lindbergh_ini(size, nic)));
            files.push((
                rt.join("controls.ini"),
                lindbergh_controls(places.wheel.as_ref()),
            ));
            Command {
                // the loader finds lindbergh.so next to the folder it starts in
                program: c.lindbergh.join("lindbergh"),
                args: vec![
                    "-c".into(),
                    rt.join("lindbergh.ini").to_string_lossy().into_owned(),
                    "-o".into(),
                    rt.join("controls.ini").to_string_lossy().into_owned(),
                    "-g".into(),
                    rt.join(game.start_folder()).to_string_lossy().into_owned(),
                ],
                env: vec![(
                    "LD_LIBRARY_PATH".into(),
                    format!("{}:{}", c.lindbergh.display(), rt.join("lib").display()),
                )],
                cwd: c.lindbergh.clone(),
            }
        }
        Route::Wal { system, profile } => {
            let root = &places.wal_root;
            files.push((
                rt.join(format!("{profile}.windowsloader")),
                format!("{}\n", game.loader_path()),
            ));
            let layer = root.join(format!("layer-{}.yaml", game.slug));
            files.push((layer.clone(), wal_layer(game, size, places.wal_port)));
            links.push((root.join("systemprofiles"), c.wal.join("systemprofiles")));
            links.push((root.join("dist/payloads"), c.wal.join("payloads")));
            if host == Host::Linux {
                links.push((root.join("wine-runners/runner"), c.runner.clone()));
                links.push((root.join("wine-runners/winetricks"), c.winetricks.clone()));
            }
            input_pipe = Some(match system {
                "ringedge" => StickLayout::HPattern4,
                "segashell" => StickLayout::Shell,
                _ => StickLayout::Sequential,
            });
            Command {
                // Windows: windowsarcadeloader's own run without Wine (patches/wal)
                program: c.wal.join(match host {
                    Host::Linux => "arcade-launcher",
                    Host::Windows => "arcade-launcher.exe",
                }),
                args: vec![
                    "run".into(),
                    rt.to_string_lossy().into_owned(),
                    "--root".into(),
                    root.to_string_lossy().into_owned(),
                    "--profile".into(),
                    layer.to_string_lossy().into_owned(),
                    "--input-pipe".into(),
                ],
                // winetricks (run by windowsarcadeloader) takes the DirectX
                // redistributable for `xact` from the package, not the network.
                // gamescope's WSI layer, which crashed gamescope 3.17 on NVIDIA
                // + Wayland with 32-bit DXVK, stays out through the SDK's
                // `gamescope::CommandLine` (`NO_WSI`) for every route.
                env: match host {
                    Host::Linux => {
                        vec![("W_CACHE".into(), c.directx.to_string_lossy().into_owned())]
                    }
                    Host::Windows => vec![],
                },
                cwd: root.clone(),
            }
        }
        // Flycast's Windows build starts its boards by its own path: a copy
        // in the runtime keeps its settings and saves there
        Route::Flycast { set } if host == Host::Windows => {
            let home = rt.join("flycast");
            let Some(port) = places.log_port else {
                return Err(format!("{} needs a port for Flycast's log.", game.title));
            };
            files.push((
                home.join("emu.cfg"),
                flycast_cfg(size, s.fullscreen, Some(port)),
            ));
            if let Some(w) = &places.wheel {
                files.push((
                    home.join("mappings")
                        .join(wheel_map::flycast_mapping_file(&w.name)),
                    wheel_map::flycast_mapping(w, wheel_map::FlycastShift::F355),
                ));
            }
            links.push((home.join(FLYCAST_EXE), c.flycast.join(FLYCAST_EXE)));
            for b in &places.bios {
                if let Some(name) = b.file_name() {
                    links.push((home.join("data").join(name), b.clone()));
                }
            }
            Command {
                program: home.join(FLYCAST_EXE),
                args: vec![rt.join(format!("{set}.zip")).to_string_lossy().into_owned()],
                // the master board reads the controls while its window is hidden
                env: vec![("SDL_JOYSTICK_ALLOW_BACKGROUND_EVENTS".into(), "1".into())],
                cwd: rt.clone(),
            }
        }
        Route::Flycast { set } => {
            let config = rt.join("flycast/config");
            let data = rt.join("flycast/data");
            files.push((
                config.join("flycast/emu.cfg"),
                flycast_cfg(size, false, None),
            ));
            if let Some(w) = &places.wheel {
                files.push((
                    config
                        .join("flycast/mappings")
                        .join(wheel_map::flycast_mapping_file(&w.name)),
                    wheel_map::flycast_mapping(w, wheel_map::FlycastShift::F355),
                ));
            }
            for b in &places.bios {
                if let Some(name) = b.file_name() {
                    links.push((data.join("flycast").join(name), b.clone()));
                }
            }
            Command {
                // the launcher's program starts each board (flycast_board)
                program: c.launcher.clone(),
                args: vec![rt.join(format!("{set}.zip")).to_string_lossy().into_owned()],
                env: vec![
                    (
                        FLYCAST_ENV.into(),
                        c.flycast
                            .join(FLYCAST_PROGRAM)
                            .to_string_lossy()
                            .into_owned(),
                    ),
                    (
                        "XDG_CONFIG_HOME".into(),
                        config.to_string_lossy().into_owned(),
                    ),
                    ("XDG_DATA_HOME".into(), data.to_string_lossy().into_owned()),
                ],
                cwd: rt.clone(),
            }
        }
        Route::Xbased => {
            let xbased_dir = rt.join("xbased");
            let cfg_path = xbased_dir.join("xbased.ini");
            let hdd_dir = xbased_dir.join("hdd");
            let fullscreen = host == Host::Windows && s.fullscreen;
            files.push((cfg_path.clone(), xbased_ini(size, fullscreen, s)));
            input_pipe = Some(StickLayout::Chihiro);
            let program = match host {
                Host::Linux => c.xbased.join(XBASED_PROGRAM),
                Host::Windows => c.xbased.join(XBASED_EXE),
            };
            let mut env = vec![
                (
                    "XBASED_DATA_DIR".into(),
                    xbased_dir.join("data").to_string_lossy().into_owned(),
                ),
                ("XBASED_INPUT_PIPE".into(), "1".into()),
                ("XBASED_NO_NETWORK".into(), "1".into()),
            ];
            if host == Host::Linux {
                env.push((
                    "XDG_CACHE_HOME".into(),
                    xbased_dir.join("cache").to_string_lossy().into_owned(),
                ));
            }
            Command {
                program,
                args: vec![
                    "--input-pipe".into(),
                    "-c".into(),
                    cfg_path.to_string_lossy().into_owned(),
                    places.game_dir.to_string_lossy().into_owned(),
                    format!("hdd={}", hdd_dir.display()),
                ],
                env,
                cwd: rt.clone(),
            }
        }
    };
    // F355's linked boards: restart a hung boot, alike cores, stop once saved
    let flycast = matches!(game.route, Route::Flycast { .. });
    Ok(Plan {
        files,
        links,
        game: game_cmd,
        gamescope: match host {
            Host::Linux => Picture {
                game: size,
                output: s.output,
                upscaler: s.upscaler,
                sharpness: s.sharpness,
                fullscreen: s.fullscreen,
                crt: Crt::Off,
            }
            .args(headless),
            Host::Windows => Vec::new(),
        },
        input_pipe,
        game_size: size,
        boot_hang: flycast.then_some(FLYCAST_BOOT_HANG),
        one_cache: flycast,
        stopped: flycast.then_some(FLYCAST_SAVED),
        one_window: flycast,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::{GameId, game};

    fn comps() -> Components {
        Components {
            lindbergh: "/c/lindbergh".into(),
            wal: "/c/wal".into(),
            runner: "/c/runner".into(),
            winetricks: "/c/winetricks".into(),
            directx: "/c/directx".into(),
            flycast: "/c/flycast".into(),
            xbased: "/c/xbased".into(),
            launcher: "/pkg/sega-launcher".into(),
        }
    }

    fn places(slug: &str) -> Places {
        Places {
            game_dir: PathBuf::from("/dump").join(slug),
            runtime: PathBuf::from("/d/runtimes").join(slug),
            wal_root: "/d/wal".into(),
            wheel: None,
            direct_drive: false,
            bios: vec![],
            log_port: None,
            wal_port: WAL_PORT,
        }
    }

    fn pedal(axis: usize, rest: i16, peak: i16) -> Option<rea_launcher::wheel::PedalAxis> {
        Some(rea_launcher::wheel::PedalAxis { axis, rest, peak })
    }

    /// A Fanatec CSL DD with the pedals on its base, as the shared
    /// wheel.ini of rea-launcher-sdk#5 calibrates it (SDL numbering): the
    /// pedals rest at +32767 and travel down, the accelerator stopping at
    /// -21488.
    fn csl_dd() -> EmuWheel {
        EmuWheel {
            name: "FANATEC Wheel".into(),
            guid: "03001464b70e00002000000000000000".into(),
            path: "/dev/input/event7".into(),
            steer_axis: 0,
            gas: pedal(1, 32767, -21488),
            brake: pedal(4, 32767, -32768),
            start: Some(9),
            coin: Some(8),
            gear_up: Some(1),
            gear_down: Some(0),
            face: [Some(2), Some(3), Some(4), Some(5)],
        }
    }

    fn with_wheel(slug: &str, s: &Settings, dd: bool) -> Plan {
        let g = crate::catalog::by_slug(slug).unwrap();
        let places = Places {
            wheel: Some(csl_dd()),
            direct_drive: dd,
            ..places(slug)
        };
        plan(g, &places, &comps(), s, "eth0", false, Host::Linux).unwrap()
    }

    /// rea-teknoparrot-sega-series#7: F355 on Flycast gets the player's
    /// wheel as an arcade mapping, from the calibration.
    #[test]
    fn flycast_gets_the_calibrated_wheel_as_its_arcade_mapping() {
        let p = with_wheel("f355", &Settings::default(), true);
        let (at, map) = p
            .files
            .iter()
            .find(|(f, _)| f.ends_with("flycast/mappings/SDL_FANATEC Wheel_arcade.cfg"))
            .expect("the mapping is written");
        assert!(at.starts_with("/d/runtimes/f355"), "{at:?}");
        for line in [
            "bind0 = 0-:btn_analog_left\n",
            "bind1 = 0+:btn_analog_right\n",
            "bind2 = 1+:btn_trigger_right\n",
            "bind3 = 4+:btn_trigger_left\n",
            "triggers = 1~,4~\n",
        ] {
            assert!(map.contains(line), "{line}in\n{map}");
        }
        let bare = plan_for(
            GameId::F355Challenge2,
            &Settings::default(),
            false,
            Host::Linux,
        );
        assert!(
            !bare
                .files
                .iter()
                .any(|(f, _)| f.to_string_lossy().contains("mappings"))
        );
    }

    #[test]
    fn xbased_ini_scales_from_native_to_8x_and_maps_upscalers() {
        let native = xbased_ini(Size::new(640, 480), false, &Settings::default());
        assert!(native.contains("scale=1\n"), "{native}");
        assert!(native.contains("upscale=fsr\n"), "{native}");
        assert!(!native.contains("aniso="), "{native}");
        assert!(native.contains("frame=0\naspect=4:3\n"), "{native}");
        assert!(native.contains("devtime=0\nnet=off\n"), "{native}");

        let deck = Settings {
            upscaler: Upscaler::Linear,
            ..Settings::default()
        };
        let ini_deck = xbased_ini(Size::new(1066, 800), false, &deck);
        assert!(ini_deck.contains("scale=2\n"), "{ini_deck}");
        assert!(ini_deck.contains("upscale=bilinear\n"), "{ini_deck}");
        assert!(ini_deck.contains("aniso=16\n"), "{ini_deck}");

        let huge = xbased_ini(Size::new(7680, 5760), true, &Settings::default());
        assert!(huge.contains("fullscreen=1\n"), "{huge}");
        assert!(huge.contains("scale=8\n"), "{huge}");
    }

    #[test]
    fn lindbergh_reads_a_csl_dd_resting_high_as_inverted_axes() {
        let ini = file(
            &with_wheel("or2sdx", &Settings::default(), false),
            "controls.ini",
        )
        .to_string();
        assert!(
            ini.contains("P1_Gas = GC0_AXIS_RIGHTTRIGGER, JOY0_AXIS_1_INVERTED\n"),
            "{ini}"
        );
        assert!(ini.contains("P1_Brake = GC0_AXIS_LEFTTRIGGER, JOY0_AXIS_4_INVERTED\n"));
        assert!(ini.contains("GearDown = KEY_Z, GC0_BUTTON_LEFTSHOULDER, JOY0_BUTTON_0\n"));
    }

    fn plan_for(id: GameId, s: &Settings, headless: bool, host: Host) -> Plan {
        let g = game(id);
        plan(g, &places(g.slug), &comps(), s, "eth0", headless, host).unwrap()
    }

    fn arg_after(args: &[String], flag: &str) -> Option<String> {
        args.iter()
            .position(|a| a == flag)
            .and_then(|i| args.get(i + 1).cloned())
    }

    fn file<'a>(p: &'a Plan, name: &str) -> &'a str {
        &p.files.iter().find(|(f, _)| f.ends_with(name)).unwrap().1
    }

    #[test]
    fn racing_classic_render_size_reaches_the_payload_and_gamescope() {
        let s = Settings {
            render: Some(Size::new(3840, 2160)),
            ..Settings::default()
        };
        let p = plan_for(GameId::RacingClassic, &s, false, Host::Linux);
        let layer = file(&p, "layer-src.yaml");
        assert!(
            layer.contains("WAL_RINGEDGE_GL_SCALE: \"3840x2160\""),
            "{layer}"
        );
        assert!(layer.contains("prefix_tricks: [xact]"));
        // the session's free block of ports, never the loader's default 33700
        assert!(layer.contains("\nport: 38000\n"), "{layer}");
        assert_eq!(arg_after(&p.gamescope, "-w").as_deref(), Some("3840"));
        assert_eq!(p.input_pipe, Some(StickLayout::HPattern4));
        assert!(p.game.args.contains(&"--input-pipe".to_string()));
        assert_eq!(file(&p, "sega-racing-classic.windowsloader"), "d1a.exe\n");
    }

    #[test]
    fn racing_classic_gets_the_fake_directinput_and_the_others_keep_theirs() {
        for host in [Host::Linux, Host::Windows] {
            let p = plan_for(GameId::RacingClassic, &Settings::default(), false, host);
            let layer = file(&p, "layer-src.yaml");
            assert!(layer.contains("\n  WAL_WINDOW_CLOSE: \"1\"\n"), "{layer}");
            assert!(layer.contains("\n  WAL_DINPUT_DISABLE: \"1\"\n"), "{layer}");
        }
        // SEGA Rally 3's own profile sets it; Daytona's I/O board is a DirectInput device
        for (id, slug) in [(GameId::SegaRally3, "sr3"), (GameId::Daytona, "dcusa")] {
            let p = plan_for(id, &Settings::default(), false, Host::Linux);
            let layer = file(&p, &format!("layer-{slug}.yaml"));
            assert!(!layer.contains(DINPUT_DISABLE), "{id:?}: {layer}");
        }
    }

    #[test]
    fn sega_rally_starts_its_program_in_the_rally_folder() {
        let p = plan_for(GameId::SegaRally3, &Settings::default(), false, Host::Linux);
        assert_eq!(file(&p, "sega-rally-3.windowsloader"), "Rally\\Rally.exe\n");
        // windowsarcadeloader looks for winetricks beside its runner
        let runners = PathBuf::from("/d/wal/wine-runners");
        assert!(
            p.links
                .contains(&(runners.join("runner"), "/c/runner".into()))
        );
        assert!(
            p.links
                .contains(&(runners.join("winetricks"), "/c/winetricks".into()))
        );
        // winetricks finds the bundled DirectX redistributable, offline
        assert!(
            p.game
                .env
                .contains(&("W_CACHE".into(), "/c/directx".into()))
        );
        let w = plan_for(
            GameId::SegaRally3,
            &Settings::default(),
            false,
            Host::Windows,
        );
        assert!(w.game.env.iter().all(|(k, _)| k != "W_CACHE"));
    }

    #[test]
    fn lindbergh_gets_its_size_interface_and_controls() {
        let s = Settings {
            render: Some(Size::new(2560, 1440)),
            ..Settings::default()
        };
        let p = plan_for(GameId::OutRun2SpSdx, &s, false, Host::Linux);
        let ini = file(&p, "lindbergh.ini");
        assert!(ini.contains("WIDTH = 2560\nHEIGHT = 1440"));
        assert!(ini.contains("NIC_NAME = \"eth0\""));
        assert!(ini.contains("GPU_VENDOR = 0"));
        assert!(ini.contains("SKIP_OUTRUN_CABINET_CHECK = true"));
        assert_eq!(p.game.cwd, PathBuf::from("/c/lindbergh"));
        let start = places("or2sdx").runtime.join("Jennifer");
        assert_eq!(
            arg_after(&p.game.args, "-g"),
            Some(start.to_string_lossy().into_owned())
        );
        assert!(p.input_pipe.is_none());
    }

    #[test]
    fn a_wheel_found_before_the_start_reaches_lindbergh_controls() {
        let pad_only = lindbergh_controls(None);
        assert!(pad_only.contains("P1_Steer = GC0_AXIS_LEFTX\n"));
        assert!(!pad_only.contains("JOY0") && !pad_only.contains("ControllerGUIDs"));
        let w = EmuWheel {
            guid: "030000006d04000067c2000011010000".into(),
            steer_axis: 0,
            gas: pedal(2, 32767, -32768),
            brake: pedal(3, -32768, 32767),
            gear_up: Some(4),
            gear_down: Some(5),
            ..EmuWheel::default()
        };
        let mut places = places("or2sdx");
        places.wheel = Some(w.clone());
        let p = plan(
            game(GameId::OutRun2SpSdx),
            &places,
            &comps(),
            &Settings::default(),
            "eth0",
            false,
            Host::Linux,
        )
        .unwrap();
        let ini = file(&p, "controls.ini");
        assert!(
            ini.contains("[ControllerGUIDs]\nP1_GUID = 030000006d04000067c2000011010000\n"),
            "{ini}"
        );
        assert!(ini.contains("P1_Steer = GC0_AXIS_LEFTX, JOY0_AXIS_0\n"));
        assert!(ini.contains("P1_Gas = GC0_AXIS_RIGHTTRIGGER, JOY0_AXIS_2_INVERTED\n"));
        assert!(ini.contains("P1_Brake = GC0_AXIS_LEFTTRIGGER, JOY0_AXIS_3\n"));
        assert!(ini.contains("GearUp = KEY_A, GC0_BUTTON_RIGHTSHOULDER, JOY0_BUTTON_4\n"));
    }

    #[test]
    fn upscaler_and_headless_reach_gamescope() {
        let p = plan_for(GameId::SegaRally3, &Settings::default(), false, Host::Linux);
        assert_eq!(arg_after(&p.gamescope, "-F").as_deref(), Some("fsr"));
        assert_eq!(arg_after(&p.gamescope, "--sharpness").as_deref(), Some("5"));
        assert!(p.gamescope.contains(&"-f".to_string()));
        let h = plan_for(GameId::SegaRally3, &Settings::default(), true, Host::Linux);
        assert_eq!(
            arg_after(&h.gamescope, "--backend").as_deref(),
            Some("headless")
        );
        assert_eq!(arg_after(&h.gamescope, "-F").as_deref(), Some("linear"));
        assert!(!h.gamescope.contains(&"-f".to_string()));
    }

    #[test]
    fn sega_rally_draws_at_one_of_its_two_sizes() {
        for (want, got) in [
            (Some(Size::new(3840, 2160)), Size::new(1920, 1080)),
            (Some(Size::new(1600, 900)), Size::new(1280, 720)),
            (None, Size::new(1280, 720)),
        ] {
            let s = Settings {
                render: want,
                force_feedback: Some(150),
                ..Settings::default()
            };
            let p = plan_for(GameId::SegaRally3, &s, false, Host::Linux);
            assert_eq!(p.game_size, got);
            let layer = file(&p, "layer-sr3.yaml");
            assert!(
                layer.contains(&format!("WAL_EUROPAR_RESOLUTION: \"{got}\"")),
                "{layer}"
            );
            // the strength is applied once, by the input thread
            assert!(layer.contains("WAL_EUROPAR_FFB: \"100\""), "{layer}");
            assert!(layer.contains("WAL_EUROPAR_FREEPLAY: \"1\""), "{layer}");
        }
    }

    #[test]
    fn on_windows_windowsarcadeloader_runs_its_windows_build_without_wine() {
        let p = plan_for(
            GameId::SegaRally3,
            &Settings::default(),
            false,
            Host::Windows,
        );
        assert_eq!(p.game.program, PathBuf::from("/c/wal/arcade-launcher.exe"));
        assert!(p.game.args.contains(&"--input-pipe".to_string()));
        let runners = PathBuf::from("/d/wal/wine-runners");
        assert!(
            !p.links.iter().any(|(at, _)| at.starts_with(&runners)),
            "no Wine runner"
        );
        assert!(
            p.links
                .contains(&("/d/wal/dist/payloads".into(), "/c/wal/payloads".into()))
        );
        assert!(p.gamescope.is_empty());
    }

    #[test]
    fn f355_starts_its_master_board_through_the_launcher_with_the_bios_linked() {
        let g = game(GameId::F355Challenge2);
        let mut pl = places(g.slug);
        pl.bios = vec!["/bios/dc/f355bios.zip".into()];
        let s = Settings {
            render: Some(Size::new(3840, 2160)),
            ..Settings::default()
        };
        let p = plan(g, &pl, &comps(), &s, "eth0", false, Host::Linux).unwrap();
        // the runtime as the places give it (Windows joins with `\\`)
        let rt = pl.runtime.clone();
        assert_eq!(p.game.program, PathBuf::from("/pkg/sega-launcher"));
        // the paths in the command line, with `/` whatever the host joins with
        let slash = |s: &str| s.replace('\\', "/");
        assert_eq!(
            p.game.args.iter().map(|a| slash(a)).collect::<Vec<_>>(),
            vec!["/d/runtimes/f355/f355twn2.zip".to_string()]
        );
        let env = |k: &str| {
            p.game
                .env
                .iter()
                .find(|(n, _)| n == k)
                .map(|(_, v)| slash(v))
        };
        assert_eq!(
            env(FLYCAST_ENV).as_deref(),
            Some("/c/flycast/usr/bin/flycast")
        );
        assert_eq!(
            env("XDG_DATA_HOME").as_deref(),
            Some("/d/runtimes/f355/flycast/data")
        );
        assert_eq!(
            env("XDG_CONFIG_HOME").as_deref(),
            Some("/d/runtimes/f355/flycast/config")
        );
        assert!(p.links.contains(&(
            rt.join("flycast/data/flycast/f355bios.zip"),
            "/bios/dc/f355bios.zip".into()
        )));
        // 4:3 scaled inside the requested 4K render size
        assert_eq!(p.game_size, Size::new(2880, 2160));
        assert_eq!(arg_after(&p.gamescope, "-w").as_deref(), Some("2880"));
        let cfg = file(&p, "flycast/config/flycast/emu.cfg");
        assert!(cfg.contains("rend.Resolution = 2160\n"), "{cfg}");
        assert!(cfg.contains("rend.AnisotropicFiltering = 16\n"), "{cfg}");
        assert!(cfg.contains("width = 2880\nheight = 2160\n"), "{cfg}");
        assert_eq!(p.boot_hang, Some(FLYCAST_BOOT_HANG));
        assert!(p.one_cache);
        assert_eq!(p.stopped, Some(FLYCAST_SAVED));
        assert!(p.input_pipe.is_none());
        assert!(p.one_window, "the session watches the slave board");
        assert!(!cfg.contains("LogServer"), "{cfg}");
        let other = plan_for(GameId::SegaRally3, &Settings::default(), false, Host::Linux);
        assert!(other.boot_hang.is_none() && !other.one_cache && other.stopped.is_none());
        assert!(!other.one_window);
    }

    /// A `GetLogicalProcessorInformationEx` buffer: cores as (efficiency
    /// class, CPU mask), level-3 caches as CPU masks.
    #[test]
    fn on_windows_f355_runs_a_copy_of_flycast_that_logs_to_the_session() {
        let g = game(GameId::F355Challenge2);
        let mut pl = places(g.slug);
        pl.bios = vec!["/bios/dc/f355bios.zip".into()];
        // the session opens the port first
        assert!(
            plan(
                g,
                &pl,
                &comps(),
                &Settings::default(),
                "eth0",
                false,
                Host::Windows
            )
            .is_err()
        );
        pl.log_port = Some(50123);
        // the runtime as the places give it (Windows joins with `\\`)
        let rt = pl.runtime.clone();
        let p = plan(
            g,
            &pl,
            &comps(),
            &Settings::default(),
            "eth0",
            false,
            Host::Windows,
        )
        .unwrap();
        // Flycast keeps emu.cfg and data\ beside its program
        assert_eq!(p.game.program, rt.join("flycast/flycast.exe"));
        assert!(p.links.contains(&(
            rt.join("flycast/flycast.exe"),
            "/c/flycast/flycast.exe".into()
        )));
        assert!(p.links.contains(&(
            rt.join("flycast/data/f355bios.zip"),
            "/bios/dc/f355bios.zip".into()
        )));
        assert_eq!(
            p.game.args,
            vec![rt.join("f355twn2.zip").to_string_lossy().into_owned()]
        );
        assert_eq!(p.game.cwd, rt);
        assert!(
            p.game
                .env
                .contains(&("SDL_JOYSTICK_ALLOW_BACKGROUND_EVENTS".into(), "1".into()))
        );
        let cfg = file(&p, "flycast/emu.cfg");
        assert!(
            cfg.contains("[log]\nLogToConsole = no\nLogToFile = no\nLogServer = 127.0.0.1:50123\n"),
            "{cfg}"
        );
        // the fullscreen setting (on by default) is Flycast's own here
        assert!(cfg.contains("fullscreen = yes\n"), "{cfg}");
        let windowed = Settings {
            fullscreen: false,
            ..Settings::default()
        };
        let p2 = plan(g, &pl, &comps(), &windowed, "eth0", false, Host::Windows).unwrap();
        assert!(file(&p2, "flycast/emu.cfg").contains("fullscreen = no\n"));
        assert!(p.one_window && p.one_cache);
        assert_eq!(p.boot_hang, Some(FLYCAST_BOOT_HANG));
        assert_eq!(p.stopped, Some(FLYCAST_SAVED));
        assert!(p.gamescope.is_empty());
    }

    #[test]
    fn flycast_slave_boards_get_the_window_and_the_master_runs_off_screen() {
        let master: Vec<String> = vec!["/d/runtimes/f355/f355twn2.zip".into()];
        assert_eq!(flycast_board(&master), Board::Master);
        // what Flycast's master passes when it starts the slave
        let slave: Vec<String> = [
            "-config",
            "naomi:BoardId=1",
            "-config",
            "naomi:SlaveCount=1",
            "f355bios",
        ]
        .map(String::from)
        .to_vec();
        assert_eq!(flycast_board(&slave), Board::Slave);
        assert!(board_env(Board::Master).contains(&("SDL_VIDEODRIVER", "offscreen")));
        assert!(board_env(Board::Master).contains(&("SDL_JOYSTICK_ALLOW_BACKGROUND_EVENTS", "1")));
        assert_eq!(board_env(Board::Slave), &[("SDL_VIDEODRIVER", "x11")]);
    }

    #[test]
    fn the_naomi_bios_is_looked_for_where_emudeck_and_mame_keep_it() {
        let g = game(GameId::F355Challenge2);
        assert_eq!(bios_specs(g).len(), 1);
        assert_eq!(bios_specs(g)[0].names, ["f355bios.zip"]);
        assert!(bios_specs(game(GameId::SegaRally3)).is_empty());
        assert!(bios_specs(game(GameId::OutRun2Sp)).is_empty());
        assert!(bios_specs(game(GameId::CrazyTaxi)).is_empty());
        let at = bios_places(Some(Path::new("/emu/bios")), Path::new("/roms/tp/f355twn2"));
        let want: Vec<PathBuf> = [
            "/emu/bios",
            "/emu/bios/dc",
            "/emu/bios/naomi",
            "/emu/bios/chihiro",
            "/roms/tp/f355twn2",
            "/roms/tp",
        ]
        .map(PathBuf::from)
        .to_vec();
        assert_eq!(at, want);
        assert_eq!(
            bios_places(None, Path::new("/g")),
            [PathBuf::from("/g"), PathBuf::from("/")]
        );
    }

    #[test]
    fn chihiro_uses_xbased_directly_on_game_dir_with_input_pipe_and_no_bios() {
        for id in [GameId::OutRun2Sp, GameId::CrazyTaxi] {
            let g = game(id);
            let pl = places(g.slug);
            let s = Settings {
                render: Some(Size::new(3840, 2160)),
                ..Settings::default()
            };
            let slash = |s: &str| s.replace('\\', "/");
            let p = plan(g, &pl, &comps(), &s, "eth0", false, Host::Linux).unwrap();
            assert_eq!(p.game.program, PathBuf::from("/c/xbased/xbased"));
            assert_eq!(p.game_size, Size::new(2880, 2160));
            assert_eq!(p.input_pipe, Some(StickLayout::Chihiro));
            assert!(p.links.is_empty(), "{:?}", p.links);
            assert_eq!(
                p.game.args.iter().map(|a| slash(a)).collect::<Vec<_>>(),
                vec![
                    "--input-pipe".to_string(),
                    "-c".to_string(),
                    format!("/d/runtimes/{}/xbased/xbased.ini", g.slug),
                    format!("/dump/{}", g.slug),
                    format!("hdd=/d/runtimes/{}/xbased/hdd", g.slug),
                ]
            );
            let env = |p: &Plan, k: &str| {
                p.game
                    .env
                    .iter()
                    .find(|(n, _)| n == k)
                    .map(|(_, v)| slash(v))
            };
            assert_eq!(
                env(&p, "XBASED_DATA_DIR").as_deref(),
                Some(format!("/d/runtimes/{}/xbased/data", g.slug).as_str())
            );
            assert_eq!(env(&p, "XBASED_INPUT_PIPE").as_deref(), Some("1"));
            assert_eq!(env(&p, "XBASED_NO_NETWORK").as_deref(), Some("1"));
            assert_eq!(
                env(&p, "XDG_CACHE_HOME").as_deref(),
                Some(format!("/d/runtimes/{}/xbased/cache", g.slug).as_str())
            );
            let ini = file(&p, "xbased/xbased.ini");
            assert!(ini.contains("fullscreen=0\n"), "{ini}");
            assert!(ini.contains("frame=0\naspect=4:3\n"), "{ini}");
            assert!(ini.contains("scale=5\nupscale=fsr\n"), "{ini}");
            assert!(ini.contains("aniso=16\ndevtime=0\nnet=off\n"), "{ini}");

            let w = plan(g, &pl, &comps(), &s, "eth0", false, Host::Windows).unwrap();
            assert_eq!(w.game.program, PathBuf::from("/c/xbased/xbased.exe"));
            assert_eq!(w.input_pipe, Some(StickLayout::Chihiro));
            assert!(w.links.is_empty());
            assert!(w.gamescope.is_empty());
            assert_eq!(
                env(&w, "XBASED_DATA_DIR").as_deref(),
                Some(format!("/d/runtimes/{}/xbased/data", g.slug).as_str())
            );
            assert_eq!(env(&w, "XBASED_INPUT_PIPE").as_deref(), Some("1"));
            assert_eq!(env(&w, "XBASED_NO_NETWORK").as_deref(), Some("1"));
            assert!(env(&w, "XDG_CACHE_HOME").is_none());
            assert!(file(&w, "xbased/xbased.ini").contains("fullscreen=1\n"));
        }
    }

    /// rea-teknoparrot-sega-series#16: Daytona Championship USA reads
    /// `[Network] Enabled / CabinetID / NumCabinets` from `ShellData.ini` and
    /// `[GameSettings] TOTAL CABINETS` from `GameSettings.ini`.
    #[test]
    fn daytona_lan_ini_patch_preserves_other_keys_and_clamps_cabinet_id() {
        let shell = "[Credit]\r\nFreeplay=0\r\n[Network]\r\nEnabled=0\r\nCabinetID=1\r\nNumCabinets=1\r\n[CalibrationData]\r\nSteeringCentre=0\r\n";
        let game = "[GameSettings]\r\nDIFFICULTY=EASY\r\nINSTANT REMATCH=YES\r\n";

        let linked = Settings {
            lan_cabinets: 4,
            cabinet_id: 2,
            ..Settings::default()
        };
        let (s_out, g_out) = patch_daytona_lan_ini(shell, game, &linked);
        assert!(s_out.contains("Freeplay=0\r\n"), "{s_out}");
        assert!(
            s_out.contains("[Network]\r\nEnabled=1\r\nCabinetID=2\r\nNumCabinets=4\r\n"),
            "{s_out}"
        );
        assert!(s_out.contains("SteeringCentre=0\r\n"), "{s_out}");
        assert!(
            g_out.contains("DIFFICULTY=EASY\r\nINSTANT REMATCH=YES\r\nTOTAL CABINETS=4\r\n"),
            "{g_out}"
        );

        // Cabinet ID above total cabinets clamps to total; single-player resets to 0 / 1 / 1.
        let clamped = Settings {
            lan_cabinets: 2,
            cabinet_id: 6,
            ..Settings::default()
        };
        let (s_clamped, _) = patch_daytona_lan_ini(&s_out, &g_out, &clamped);
        assert!(s_clamped.contains("CabinetID=2\r\nNumCabinets=2\r\n"));

        let (s_off, g_off) = patch_daytona_lan_ini(&s_out, &g_out, &Settings::default());
        assert!(
            s_off.contains("[Network]\r\nEnabled=0\r\nCabinetID=1\r\nNumCabinets=1\r\n"),
            "{s_off}"
        );
        assert!(g_off.contains("TOTAL CABINETS=1\r\n"), "{g_off}");
    }
}
