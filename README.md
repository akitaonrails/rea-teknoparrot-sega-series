# Sega Racing Arcade Series Launcher

Play your own dumps of seven Sega arcade racers on Linux, with your wheel
or pad: OutRun 2 SP SDX, OutRun 2 SP Special Tours, Crazy Taxi High Roller,
SEGA Rally 3, SEGA Racing Classic, Daytona Championship USA and F355
Challenge 2. Point the
launcher at the folder with your TeknoParrot game folders and press **Play**.
The loaders, Wine and the settings each game needs come with it or are set up
for you. Your game folders are only read, never changed: every game plays
from the launcher's own private copy.

This project contains no game files: you need your own dumps.

> **Work in progress.** OutRun 2 SP SDX, OutRun 2 SP Special Tours, Crazy Taxi
> High Roller, SEGA Rally 3, SEGA Racing Classic and Daytona Championship USA
> play through the launcher on Linux, and F355 Challenge 2 runs in Flycast up
> to 4K (4:3). OutRun 2 SP Special Tours and Crazy Taxi High Roller run in the
> bundled xbased (Linux and Windows) directly from your dump folders without
> Chihiro BIOS files. Wheels, real Windows and the Steam Deck are not tested on
> hardware yet ([docs/RUNTIME_NOTES.md](docs/RUNTIME_NOTES.md)). Reports are
> welcome at
> <https://github.com/akitaonrails/rea-teknoparrot-sega-series/issues>.

<!-- Showcase video: the owner records it and hosts it outside the
repository, with its poster image. -->

## Problems this launcher solves

| Problem | What the launcher does |
| --- | --- |
| Each cabinet needs its own loader, Wine setup and tweaks. | One window finds every game in your folders and starts each with the right loader: lindbergh-loader for OutRun 2 SP SDX, xbased for OutRun 2 SP Special Tours and Crazy Taxi High Roller, Flycast for F355 Challenge 2, and windowsarcadeloader for SEGA Rally 3, SEGA Racing Classic and Daytona Championship USA. |
| TeknoParrot doesn't run on Linux, and its loader refuses Wine. | Open loaders made for Linux run the games natively or under a bundled Wine (GE-Proton); Daytona Championship USA gets a windowsarcadeloader profile written for this launcher. |
| SEGA Racing Classic's sound crashes under plain Wine. | The prefix gets native XAudio2 the first time, from Microsoft's runtime inside the package (no download). |
| OutRun 2 SP SDX stops at its cabinet check on a PC. | The launcher turns on lindbergh-loader's cabinet-check skip. |
| The cabinets had a 4-speed H lever, a handbrake and four view buttons. | Paddles or shoulder buttons shift up and down; the launcher turns that into the H lever's gears, and one view button walks through the four cameras. |
| A wheel turns 900° or more; the cabinets turned 270°. | The launcher reads your wheel and sets the steering lock you pick (270° by default), with force feedback from the game at the strength you choose. |
| Games write logs, settings and rankings next to their files. | Those folders are real copies in the launcher's runtime, so your dumps stay untouched (they're mounted read-only while a game runs). |
| Cabinet resolutions are small (800×480, 1280×720). | Each game draws at a larger size where it can, and the picture is scaled to your screen with FSR. |

## Screenshots

| Games | Controls | Settings |
| --- | --- | --- |
| ![The Games page: SEGA Rally 3 selected, its edition and folder, Play, and a tile per game](docs/images/launcher-games.jpg) | ![The Controls page: the wheels and pads found, the pad layout and a live check of steering, pedals and buttons](docs/images/launcher-controls.jpg) | ![The Settings page for SEGA Rally 3: look, resolution, screen size, upscaler, steering lock, force feedback](docs/images/launcher-settings.jpg) |

## What you need

- Your own TeknoParrot dumps of the games, one folder each, as the community
  shares them (the launcher knows each game by the SHA-256 of its main
  file, and lists any build it doesn't know). For **Daytona Championship USA**,
  the supported build is **New Season Edition (v190306)** (`Daytona.exe`
  SHA-256 `8ba4048f6b5695b3c600b6959d780be1a44bfdebc23e1337e8490a3577cf0eb5`).
- Linux on x86-64 with a Vulkan driver, gamescope and bubblewrap (most
  gaming setups have them). The release package brings Wine, the loaders
  and everything else.
- Your BIOS folder, for F355 Challenge 2 only (EmuDeck's `bios` folder
  works): F355 Challenge 2 needs MAME's `f355bios.zip`. The two Chihiro
  games need no BIOS files.
- A wheel or a gamepad. The keyboard works for menus only.

The launcher runs the dumps as the arcade community distributes them. Their
loaders answer the cabinets' security and I/O boards; the launcher itself
doesn't remove or patch any protection, and can't help you get the games.

## Download and install

1. Download `SegaRacingLauncher-<version>-linux-x86_64.tar.gz` from the
   [latest release](https://github.com/akitaonrails/rea-teknoparrot-sega-series/releases/latest).
2. Unpack it anywhere you like (it stays in its folder).
3. Run `sega-launcher` from that folder.

A Windows package (`…-windows-x86_64.zip`) is built too; it runs the
windowsarcadeloader games, the two Chihiro games (xbased, which needs a
Vulkan driver) and F355 Challenge 2 without Wine. It is not tested on
Windows yet.

## First run

The first window asks for the folder that holds your game folders. Type its
path and press **Add folder**; add more folders if your games are spread out.
The launcher looks inside, lists what it found, and opens the hub. For
F355 Challenge 2, add your BIOS folder under **Settings → Folders and BIOS**.

## The settings window

- **Games**: a tile per game, its picture, edition, folder and state, and
  **Play**. A game that can't start yet says why.
- **Controls**: the wheels and pads the launcher sees, which one drives the
  car, the pad layout, and a live check of steering, pedals and buttons.
- **Settings**: the selected game's picture and wheel options, saved as you
  change them, plus your game folders and BIOS folder.

Everything works with a mouse, the keyboard or a pad: the d-pad or left
stick moves, A chooses, B goes back, Start plays, Y opens Settings, the
shoulder buttons change tabs, and `F11` toggles the launcher window between
windowed and full screen. While a game runs the pad belongs to the game, and
`Alt+F4` (or closing the game window) exits the running game cleanly back to
the launcher across all four loaders (`windowsarcadeloader`, `xbased`,
`lindbergh-loader` and `Flycast`).
Options a game can't use here are shown greyed out with the reason (on
Windows: the screen-size, upscaler, sharpness and full-screen rows, which
are for gamescope on Linux).

## Gamepad

Pads and wheels are read through SDL 3.4.22 (including the Nintendo Switch 2
Pro Controller over USB). Triggers are the pedals, the left stick steers, the
shoulder buttons shift, Y changes the view, B is SEGA Rally 3's handbrake,
Start (or A) starts, Back inserts a coin. On a wheel, the paddles shift.

The cabinet's **Operator test menu** and **Service** buttons have no pad
button by default (the keyboard has them on `F1` / `F2`). The Controls page
lists them with `-`: click **Change** beside one to put it on a spare pad
button, a wheel button or a USB button box. They reach the games the launcher
feeds through its input pipe and whose cabinet has those switches: OutRun 2
SP Special Tours and Crazy Taxi High Roller (xbased) and SEGA Racing Classic.
SEGA Rally 3 and Daytona Championship USA ignore them (their emulated I/O
boards in windowsarcadeloader have no Test or Service input), and OutRun 2 SP
SDX and F355 Challenge 2 read the controllers themselves (OutRun 2 SP SDX:
`T` and `S` on the keyboard).

### Keyboard

SEGA Rally 3, SEGA Racing Classic, Daytona Championship USA, OutRun 2 SP
Special Tours and Crazy Taxi High Roller also support keyboard driving while
the game window has focus, with smooth digital-to-analog steering ramp, fast
counter-steering and auto-centring:

| Key | Cabinet |
|---|---|
| `Left` / `Right` or `A` / `D` | Steering |
| `Up` or `W` | Gas |
| `Down` or `S` | Brake |
| `E` / `Q` | Shift up / down |
| `V` | View change |
| `Space` | Handbrake (SEGA Rally 3) / Brake boost |
| `Enter` | Start |
| `5` | Coin |
| `I` / `J` / `K` / `L` | Menu D-pad (Up / Left / Down / Right) |
| `F1` / `F2` | Test / Service |

You can override any keyboard binding in `controls.cfg` alongside `pad_*`
lines (`key_steer_left`, `key_steer_right`, `key_accel`, `key_brake`,
`key_dpad_up`, `key_dpad_down`, `key_dpad_left`, `key_dpad_right`, and
`key_<button>`, for example `key_accel = rshift` or `key_view = c`; `none`
unbinds an action).

## Options

Each game keeps its own options. Every option is a line in that game's
settings file and a flag for `--play <game>` or `--set <game>`. A game's
look is decided for your screen the first time its settings are read
(the window knows the screen; the command line on Linux doesn't, so it
uses the 1920×1080 look for that run without saving it). `--look` comes
first and the other flags win; any picture flag makes the look Custom.

| Option | Flag | What it changes |
| --- | --- | --- |
| Look | `--look original\|recommended\|steam_deck` | The picture options at once: the cabinet's picture, sharper for your screen, or for the Steam Deck |
| Game resolution | `--render <WxH>\|native` | The size the game draws at |
| Screen size | `--output <WxH>` | The size it is shown at on your screen |
| Upscaler | `--upscaler fsr\|nis\|linear\|nearest` | How the picture is enlarged |
| Sharpness | `--sharpness 0-20` | FSR and NVIDIA Image Scaling sharpness (0 is sharpest) |
| Full screen | `--fullscreen on\|off` | Full screen or a window |
| Steering lock | `--steering-lock 180\|270\|360\|540\|900\|full` | How far your wheel turns lock to lock in the game |
| Force feedback | `--force-feedback 0-200` | The wheel's force, in percent of the game's; Auto (unset, one step below Off) is the game's own, or 50 % on a direct-drive wheel |
| Invert force feedback | `--invert-ffb on\|off` | Flip steering force feedback direction for wheels whose Windows driver reverses constant-force polarity (such as Thrustmaster T300RS) |
| Stick dead zone | `--deadzone 0-30` | How far a stick moves before the car steers |
| LAN cabinets | `--lan-cabinets 1-8` | Total linked cabinets for Daytona Championship USA on a `192.168.1.x` LAN (`1` = single player) |
| Cabinet ID | `--cabinet-id 1-8` | This PC's cabinet number in a linked Daytona Championship USA race (`1` = Master, `2` to `8` = Slave) |

Other commands: `--list` (what was found; works while the window is open),
`--check [<game>]` (what could start, without starting), `--library
<folder>`, `--remove-library <folder>` (or the **Remove** button under
**Folders and BIOS**), `--bios <folder>`, `--help`. `--game <game>` is
`--set`'s old name.

## Where things live

- Settings, runtimes and logs: `~/.local/share/rea-sega/` (`launcher.cfg`,
  `settings/<game>.cfg`, `runtimes/<game>/` with each game's saves, rankings
  and `session.log`, `saves/<game>/` with a copy of the Chihiro games'
  settings and records, `wal/` with the Wine prefix).
- On Windows: `%LOCALAPPDATA%\rea-sega\`.

## Troubleshooting

- **A game says it is not in your folders**: run `sega-launcher --list`. An
  unknown build is listed with its SHA-256; please
  [report it](https://github.com/akitaonrails/rea-teknoparrot-sega-series/issues/new?template=unknown-edition.yml).
- **A game stops right away**: the launcher says so, with the lines of the
  game's log that tell why; the whole log is `runtimes/<game>/session.log`,
  and every message is also in `launcher.log`.
- **The wheel turns the wrong way, pulls to full lock on its own, or turns too
  far**: turn on **Invert force feedback** (`--invert-ffb on`) in that game's
  Settings when a wheel driver reverses constant-force polarity (seen on
  Thrustmaster T300RS on Windows, [#17](https://github.com/akitaonrails/rea-teknoparrot-sega-series/issues/17)).
  Set **Steering lock** to `270°` in the game's Settings (and if you want a
  physical stop at 270° on a 1080° wheel, set the rotation angle to 270° in
  Thrustmaster Control Panel as well). Use `Alt+F4` (or the hub's **Stop**
  button) to exit Windows arcade games cleanly.
- **Daytona Championship USA LAN multiplayer**: set **LAN cabinets** to the
  total number of PCs (`2` to `8`) on every machine and give each PC a distinct
  **Cabinet ID** (`1` = Master, `2` to `8` = Slave). `Daytona.exe` broadcasts
  over `192.168.1.255`, so all participating PCs should be on the same
  `192.168.1.x` subnet with `Daytona.exe` allowed through the firewall
  ([#16](https://github.com/akitaonrails/rea-teknoparrot-sega-series/issues/16)).
- **Windows reports `os error 225` ("file contains a virus or potentially
  unwanted software")**: Windows Defender quarantined `arcade-launcher.exe`,
  `wal-loader.exe` or a payload DLL inside `components\wal`. Verify the release
  zip against `SHA256SUMS` or `gh attestation verify` first, then restore the
  file or exclude the launcher's `components\wal` folder in Windows Security.
- **A direct-drive wheel (Fanatec CSL DD / GT DD Pro, MOZA, Simucube…)
  shakes from side to side when you let go**: SEGA Rally 3 and Daytona
  centre the wheel themselves, 60 times a second and a few hundredths of
  a second late; the cabinets' heavy geared motors damped that, a
  direct-drive base doesn't, so an undamped loop rocks from lock to lock at
  any strength. The launcher applies 250 Hz software steering-velocity
  damping directly against the constant-force channel (so damping still works
  when the OS or wheel driver ignores `SDL_HAPTIC_DAMPER`), ramps the
  cabinet's 15-step centring force smoothly inside a 3 % centre band, keeps a
  hardware damper and friction floor active on direct-drive bases, and plays
  at 50 % strength when Force feedback is set to Auto. If your base still
  oscillates, tell us (with `launcher.log`), and raise your wheel base's own
  damper (Fanatec's NDP, natural damper, in its tuning menu) rather than
  lowering it, or widen the steering lock: at 270° on a 1080° wheel every
  degree you turn is four in the game, so the game's centring feels four
  times as stiff.
- **The pedals do nothing or stop short**: calibrate them in the Controls
  tab; the calibration (`wheel.ini`) feeds the windowsarcadeloader and
  Chihiro games directly and is written out for lindbergh-loader and Flycast.
- **Chrome, Brave, Edge, Microsoft Defender or another scanner flags or blocks
  the Windows `.zip`**: the package is built on GitHub's own runners from the
  pinned sources in `.github/workflows/build.yml`, and it isn't code-signed.
  Chrome and Brave warn on new unsigned `.zip` releases that hold `.exe` and
  `.dll` files until enough people download them
  ([#15](https://github.com/akitaonrails/rea-teknoparrot-sega-series/issues/15)),
  and its loader (`wal-loader.exe`) starts a game paused to load the cabinet's
  payload DLL into it, which is also what machine-learning heuristics look for
  in unsigned downloads (0.8.2 was flagged as `Trojan:Win32/Suschil!rfn`,
  [#12](https://github.com/akitaonrails/rea-teknoparrot-sega-series/issues/12)).
  Since 0.9.0 the package carries only the payloads its three Windows-built
  games use, and since 0.11.1 every bundled `windowsarcadeloader` `.exe` and
  `.dll` carries PE version metadata and an `asInvoker` manifest. If Chrome or
  Brave blocks the download in the toolbar, open `chrome://downloads` or
  `brave://downloads` and choose **Keep dangerous file**, or download the
  release from a terminal with
  `gh release download --repo akitaonrails/rea-teknoparrot-sega-series --pattern '*-windows-x86_64.zip'`.
  Before keeping the file or adding a scanner exclusion, verify that your
  download matches the published hash: compare
  `Get-FileHash SegaRacingLauncher-*-windows-x86_64.zip -Algorithm SHA256`
  (PowerShell) with `SHA256SUMS` on the release page, or run
  `gh attestation verify SegaRacingLauncher-*-windows-x86_64.zip --repo akitaonrails/rea-teknoparrot-sega-series`.
- Anything else: [open a bug report](https://github.com/akitaonrails/rea-teknoparrot-sega-series/issues/new?template=bug-report.yml)
  with the game's `session.log`.

## Known limitations

- Daytona Championship USA: the view and gear buttons are mapped from the
  game's own table but not yet seen working in a race (races so far used the
  automatic transmission). Coins are needed (free play off).
- F355 Challenge 2's two linked boards sometimes fail to find each other at
  boot; the launcher then starts the game again by itself, so the first
  start can take a minute or two. The Windows version was tried under Wine
  only, not yet on Windows itself.
  A wheel is given to Flycast as an arcade mapping made from your
  calibration; it has not been tried with a real wheel yet.
- OutRun 2 SP SDX runs only in the Linux version (it's a Linux game).
- OutRun 2 SP Special Tours and Crazy Taxi High Roller: the Windows build of
  xbased is made but has not been run yet, on Windows or under Wine. Records
  and settings saved by the xemu builds (0.8.x) don't carry over to xbased;
  the old files stay where they were.
- No wheel has been tried on hardware yet.

## Uninstall

Delete the launcher's folder, then `~/.local/share/rea-sega/` (on Windows
`%LOCALAPPDATA%\rea-sega\`). That folder holds the games' rankings and
operator settings: copy `runtimes/` first if you want to keep them.

## For developers

Rust workspace: `crates/sega-core` (catalog, runtime folder rules,
option table, launch plans; host-tested) and `crates/sega-launcher` (the
hub's backend, the command line, sessions, the input wire). `AGENTS.md` has
the checks and the layout.

```sh
cargo test --workspace
scripts/build-components.sh dist/components    # lindbergh-loader, windowsarcadeloader, xbased, Flycast, GE-Proton, winetricks, DirectX redist
SEGA_COMPONENTS=dist/components cargo run -p sega-launcher
```

## How it works

Each game runs from a private runtime folder: links to the dump, real
copies of what the game writes. OutRun 2 SP Special Tours and Crazy Taxi
High Roller run in xbased directly from their read-only dump folders (no
BIOS files and no FATX image repacking), while SEGA Rally 3 and SEGA Racing
Classic run in windowsarcadeloader under GE-Proton's Wine (Daytona through a
profile of our own that plays the Sega Shell and its force feedback helper).
For all five of those games, the launcher feeds the cabinet's controls
through its input pipe and plays the force feedback it sends back. OutRun 2
SP SDX runs natively in lindbergh-loader, which reads the controls itself,
and F355 Challenge 2 runs its two linked NAOMI boards in Flycast. Every game
runs in gamescope (scaling) inside bubblewrap (the dumps read-only).

## Built on rea-launcher-sdk

The hub window, the command line, the library scan, the runtime folder of
links, gamescope's command line, the game's process group and its run, the
SDL input thread, the option table, settings parsing, wheel and pad logic,
force feedback, messages, single instance, packaging and CI come from
[rea-launcher-sdk](https://github.com/akitaonrails/rea-launcher-sdk) (its
TeknoParrot hub modules, shared with the Initial D, Nintendo and Wangan
launchers), pinned by tag in `Cargo.toml` and vendored in `sdk/`. The game
catalog, the routes, what each game's runtime folder holds, F355's boards,
the cabinets' button layouts, the look and the windowsarcadeloader patches
are this launcher's own.

## Contributing

- **About these games** (their editions, routes, settings, this README):
  issues and pull requests here.
- **Shared code** (settings-window widgets, the option table, wheel and pad
  logic, packaging helpers, CI workflows, anything under `sdk/`): issues and
  pull requests at [rea-launcher-sdk](https://github.com/akitaonrails/rea-launcher-sdk/issues).
- **How to tell:** code under `sdk/` or from a `rea_launcher*` crate is the
  SDK's. If the same problem would happen with another rea launcher, it's
  the SDK's. Not sure? Open it here and it will be moved.
- Never patch `sdk/` or copy SDK code here: fix the SDK and bump the tag.
- Never attach game files (executables, saves, BIOS, data) to an issue.
- Test reports are welcome: [bug report](https://github.com/akitaonrails/rea-teknoparrot-sega-series/issues/new?template=bug-report.yml).

## Credits

- [lindbergh-loader](https://github.com/lindbergh-loader/lindbergh-loader) (the Lindbergh Development Team): runs OutRun 2 SP SDX.
- [windowsarcadeloader](https://github.com/aderumier/windowsarcadeloader) (Alexandre Derumier): runs SEGA Rally 3, SEGA Racing Classic and, with our profile, Daytona Championship USA.
- [xbased](https://github.com/crazyriddler/xbased) (crazyriddler): runs OutRun 2 SP Special Tours and Crazy Taxi High Roller.
- [Flycast](https://github.com/flyinghead/flycast) (flyinghead): runs F355 Challenge 2.
- [GE-Proton](https://github.com/GloriousEggroll/proton-ge-custom) (GloriousEggroll) and [Wine](https://www.winehq.org/): the Windows games on Linux.
- [winetricks](https://github.com/Winetricks/winetricks): native XAudio2 in the prefix.
- [SDL](https://www.libsdl.org/): wheels, pads and force feedback.
- TeknoParrot (Teknogods): its GPL-era UI documented each cabinet's controls.
- Barlow fonts (Jeremy Tribby, SIL OFL).
- [rea-launcher-sdk](https://github.com/akitaonrails/rea-launcher-sdk).

Full list with licences: [THIRD_PARTY.md](THIRD_PARTY.md).

## Legal

OutRun 2 SP, Crazy Taxi, SEGA Rally 3, SEGA Racing Classic and Daytona are
trademarks of SEGA or their owners. This project is not affiliated with or
endorsed by SEGA, TeknoParrot or any of the projects above. It contains no
game files and only runs dumps you own. Our code is GPL-3.0-or-later
([LICENSE](LICENSE)), because the bundled windowsarcadeloader is GPL-3.0;
bundled parts keep their licences ([THIRD_PARTY.md](THIRD_PARTY.md)), and
their sources are listed in the packages' `licenses/SOURCES.txt`.
