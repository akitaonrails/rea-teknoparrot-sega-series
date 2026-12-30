# Changelog

All notable changes to this launcher. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/); versions follow
[Semantic Versioning](https://semver.org/).

## Unreleased

## 0.12.1 - 2026-12-30

### Changed

- Updated `rea-launcher-sdk` to `v0.21.1`.
- Updated the bundled Linux Wine runner (`components/runner`) from
  `GE-Proton11-19` to `GE-Proton11-20`
  ([#19](https://github.com/akitaonrails/rea-teknoparrot-sega-series/issues/19)).

### Fixed

- Windows DirectInput8 wheels (such as Logitech G29): refreshed joystick axes
  immediately after opening devices in `Devices::scan` and populated missing
  gas or brake pedals incrementally when DirectInput reports zeroed axes on
  startup or a saved `wheel.ini` omits pedal entries (`rea-launcher-sdk`
  `v0.21.1`;
  [rea-teknoparrot-initial-d-series#57](https://github.com/akitaonrails/rea-teknoparrot-initial-d-series/issues/57)).

## 0.12.0 - 2026-12-27

### Added

- **Invert force feedback** (`invert_ffb` / `--invert-ffb`): flips the sign of
  the steering constant force channel for wheels whose Windows DirectInput
  driver reverses force feedback polarity (such as the Thrustmaster T300RS;
  [#17](https://github.com/akitaonrails/rea-teknoparrot-sega-series/issues/17)).
- **Daytona Championship USA LAN link play** (`lan_cabinets` /
  `--lan-cabinets` and `cabinet_id` / `--cabinet-id`): configures the private
  runtime copies of `Sega/ShellData/ShellData.ini` (`[Network] Enabled`,
  `CabinetID`, `NumCabinets`) and `Sega/ShellData/GameSettings.ini`
  (`[GameSettings] TOTAL CABINETS`) for 2 to 8 linked cabinets on a
  `192.168.1.x` subnet (`1` = Master, `2..=8` = Slave) without modifying the
  read-only game folder
  ([#16](https://github.com/akitaonrails/rea-teknoparrot-sega-series/issues/16)).

### Changed

- Updated `rea-launcher-sdk` to `v0.21.0`.

### Fixed

- Corrected Thrustmaster T300RS (`044f:b66e`) default shift paddle indices to
  button 2 (right paddle / shift up) and button 1 (left paddle / shift down),
  rendered the hub's running and error overlays in foreground areas so
  clicking `OK` always dismisses error dialogs, and skipped Linux-only blocked
  first games on Windows startup so the Settings tab opens on a playable game
  instead of showing locked wheel controls
  ([#17](https://github.com/akitaonrails/rea-teknoparrot-sega-series/issues/17)).

## 0.11.1 - 2026-12-25

### Fixed

- Windows (`patches/wal/0010`): embedded PE `VS_VERSION_INFO` version resources
  in all bundled `windowsarcadeloader` executables and payload DLLs
  (`arcade-launcher.exe`, `wal-loader.exe`, `wal_europar.dll`,
  `wal_ringedge.dll`, `wal_segashell.dll`) plus `asInvoker` manifests on the
  loader executables, and documented how to keep and verify the unsigned Windows
  `.zip` in Chrome and Brave (`chrome://downloads`, `brave://downloads`,
  `gh release download`, `SHA256SUMS`, `gh attestation verify`)
  ([#15](https://github.com/akitaonrails/rea-teknoparrot-sega-series/issues/15)).
- Windows (`patches/wal/0010`): enabled Per-Monitor V2 DPI awareness before
  payload window creation so Windows display scaling (125%, 150%, 200%) does
  not shrink the effective render buffer, redirected RingEdge OpenGL
  `glBindFramebuffer(GL_FRAMEBUFFER, 0)` binds to the supersampled offscreen
  framebuffer when `WAL_RINGEDGE_GL_SCALE` is active, and stripped
  `FILE_FLAG_NO_BUFFERING` on redirected cabinet file opens so 512-byte file
  I/O succeeds on native 4Kn (4096-byte logical sector) NVMe SSDs
  ([rea-teknoparrot-initial-d-series#52](https://github.com/akitaonrails/rea-teknoparrot-initial-d-series/issues/52),
  [rea-teknoparrot-initial-d-series#55](https://github.com/akitaonrails/rea-teknoparrot-initial-d-series/issues/55)).

## 0.11.0 - 2026-12-22

### Added

- The Controls page lists the cabinet's **Operator test menu** and **Service**
  buttons (no default pad button), so they can go on a spare pad button, a
  wheel button or a USB button box. They reach OutRun 2 SP Special Tours,
  Crazy Taxi High Roller and SEGA Racing Classic; SEGA Rally 3 and Daytona
  Championship USA have no Test or Service input in windowsarcadeloader, and
  OutRun 2 SP SDX and F355 Challenge 2 read the controllers themselves
  ([rea-teknoparrot-initial-d-series#54](https://github.com/akitaonrails/rea-teknoparrot-initial-d-series/issues/54)).

### Changed

- Updated `rea-launcher-sdk` to `v0.19.0`.

### Fixed

- Windows: DirectInput wheels (such as the Moza R3) are found again and get
  DirectInput force feedback. Since `0.10.0` (`rea-launcher-sdk` `v0.17.0`) the
  Windows build's SDL3 had no DirectInput8 joystick or haptic backend, so such a
  wheel showed "No controller found"
  ([rea-teknoparrot-initial-d-series#53](https://github.com/akitaonrails/rea-teknoparrot-initial-d-series/issues/53)).

## 0.10.2 - 2026-12-21

### Changed

- Updated the bundled Linux Wine runner (`GE-Proton`) from `GE-Proton11-17` to
  `GE-Proton11-19`
  ([#14](https://github.com/akitaonrails/rea-teknoparrot-sega-series/issues/14)).

## 0.10.1 - 2026-12-20

### Changed

- Updated `rea-launcher-sdk` to `v0.18.0`.

### Fixed

- Linux / CachyOS / SteamOS / Arch (Lindbergh games such as OutRun 2 SP SDX,
  [rea-teknoparrot-initial-d-series#49](https://github.com/akitaonrails/rea-teknoparrot-initial-d-series/issues/49)):
  - Per-game Linux environment variables (`LD_LIBRARY_PATH`, `WINE`, etc.) are
    now passed inside `bwrap` (`--setenv`) or after `gamescope --` via
    `CommandLine::argv_with_env` (`rea-launcher-sdk` `v0.18.0`), preventing
    `cap_sys_nice=eip` (`AT_SECURE=1`) on `/usr/bin/gamescope` or a setuid
    `bwrap` from stripping `LD_LIBRARY_PATH`.
  - `scripts/lindbergh-in-container.sh` and `scripts/build-components.sh` now
    copy `libssl.so.0.9.7`, `libcrypto.so.0.9.7`, `libopenal.so.0` and
    `LICENSE.md` inside the build container and match `/out` ownership to
    `stat -c '%u:%g' /src` for rootless Podman compatibility, and
    `check_components` verifies all required 32-bit Lindbergh runtime libraries.
- Scrubbed inherited host `HTTP_PROXY`, `HTTPS_PROXY`, `ALL_PROXY` and
  `FTP_PROXY` variables (`NO_PROXY=*`) on spawned game session commands via
  `rea_launcher::session::scrub_proxy_env`
  ([rea-teknoparrot-initial-d-series#48](https://github.com/akitaonrails/rea-teknoparrot-initial-d-series/issues/48)).

## 0.10.0 - 2026-12-19

### Added

- Focus-gated keyboard driving across SEGA Rally 3, SEGA Racing Classic,
  Daytona Championship USA, OutRun 2 SP Special Tours, and Crazy Taxi High
  Roller, with smooth digital-to-analog steering ramp, fast counter-steering,
  auto-centring, conflict-free `Arrows` + `WASD` arcade defaults, and optional
  `key_*` overrides in `controls.cfg`
  ([rea-teknoparrot-initial-d-series#34](https://github.com/akitaonrails/rea-teknoparrot-initial-d-series/issues/34)).

### Changed

- Updated `rea-launcher-sdk` to `v0.17.0`, moving controller and wheel input
  from dynamically linked SDL2 to statically linked SDL 3.4.22 (`sdl3-sys`)
  with dynamic `libusb-1.0` loading (`libusb-1.0.dll` 1.0.30 bundled on
  Windows, system `libusb-1.0.so.0` on Linux) so USB HID gamepads including the
  Nintendo Switch 2 Pro Controller (`057e:2069`) initialize over USB out of the
  box
  ([rea-teknoparrot-initial-d-series#32](https://github.com/akitaonrails/rea-teknoparrot-initial-d-series/issues/32)).

### Fixed

- Direct-drive wheel force feedback oscillation in Daytona Championship USA and
  SEGA Rally 3: added 250 Hz software steering-velocity damping directly on the
  constant-force output (stabilising the delayed cabinet centring loop even when
  the OS or wheel driver ignores `SDL_HAPTIC_DAMPER`), a 3% linear centre ramp
  so quantised 15-step arcade drive-board bytes cannot chatter across zero, a
  0.35 hardware damper with a 50% minimum damper floor on direct-drive bases,
  and live steering-angle wiring into `GameShaper::shape_with_steer`
  ([#6](https://github.com/akitaonrails/rea-teknoparrot-sega-series/issues/6)).

## 0.9.1 - 2026-12-19

### Added

- `--remove-library <folder>` CLI flag (alongside the Remove button on the
  Folders and BIOS page) to remove a saved game library folder without editing
  `launcher.cfg` by hand
  ([#13](https://github.com/akitaonrails/rea-teknoparrot-sega-series/issues/13)).
- Added Logitech RS50 Direct Drive base (`046d:c276`) and dual-clutch rim
  pedal axis recognition via `rea-launcher-sdk v0.16.0`.

### Changed

- Updated `rea-launcher-sdk` to `v0.16.0`.
- Documented `F11` (launcher fullscreen toggle), `Alt+F4` / window-close exit
  across all loaders, `--remove-library`, and the supported Daytona
  Championship USA edition (`New Season Edition`, v190306, `Daytona.exe`
  SHA-256 `8ba4048f…`) in `README.md`
  ([#13](https://github.com/akitaonrails/rea-teknoparrot-sega-series/issues/13)).

### Fixed

- Enabled `WAL_WINDOW_CLOSE=1` and added
  `patches/wal/0008-window-close-request-ends-the-game.patch` for SEGA Rally 3,
  SEGA Racing Classic, and Daytona Championship USA so `Alt+F4` and `WM_CLOSE`
  end the running game cleanly instead of being ignored by borderless cabinet
  popups
  ([#13](https://github.com/akitaonrails/rea-teknoparrot-sega-series/issues/13)).
- Linux / SteamOS / Bazzite Gaming Mode: when the launcher is already running
  inside an outer `gamescope` session (`GAMESCOPE_WAYLAND_DISPLAY`), it skips
  spawning a nested `gamescope` wrapper while keeping `NO_WSI` and read-only
  `bwrap` binds.
- Windows (`winhost` in `patches/wal/0009-winhost-supervise-background-processes.patch`):
  background helper processes are supervised and report missing PE imported
  DLLs on early exit (`0xC0000135` / `0xC000007B`) instead of hanging.

## 0.9.0 - 2026-12-14

### Changed

- Updated `rea-launcher-sdk` to `v0.15.1`.
- The weekly upstream watch skips GE-Proton releases whose author marked
  them "bugged" (GE-Proton 11-18), as the other hubs do, and a librashader
  release that uploads no files is a warning instead of an issue
  ([#11](https://github.com/akitaonrails/rea-teknoparrot-sega-series/issues/11)).
- Replaced `Tovarichtch/xemu` with `xbased` 1.3.1 (`crazyriddler/xbased`,
  GPL-3.0-or-later, built from pinned source with `patches/xbased/0001`) for
  OutRun 2 SP Special Tours and Crazy Taxi High Roller on Linux and Windows:
  - Both Chihiro games now open your read-only dump folders directly in place,
    removing all six MAME Chihiro BIOS and EEPROM prerequisites and eliminating
    the ~880 MiB FATX `.bin` repacking step (upgrading runtimes automatically
    reclaim any leftover `<game>.bin` image). Only F355 Challenge 2 still needs
    a BIOS folder (`f355bios.zip`).
  - Added `--input-pipe` to `xbased` so the launcher's own SDL input service
    drives both Chihiro games: calibrated multi-device wheels and split-USB
    pedals (`wheel.ini`), custom pad bindings (`controls.cfg`), steering lock,
    direct-drive 50 % auto gain and damped force-feedback shaping (`#6`), and
    `--input-script` automated runs now apply to OutRun 2 SP Special Tours and
    Crazy Taxi High Roller.
  - Fixed Linux case-insensitive `boot.id` XBE resolution (`\OUTRUN2.XBE` vs
    `outrun2.xbe`) and enabled Chihiro DIMM RAM disc speed (`devtime=0`) so
    Crazy Taxi High Roller streams straight into attract mode and gameplay at
    60 fps on Vulkan with internal scaling up to 8x and FSR 1.
  - Chihiro NVRAM (`chihiro/*.nv`) and `eeprom.bin` mirror between
    `runtimes/<game>/xbased/hdd/` and `saves/<game>/`, while leaving any
    existing files in `saves/<game>/` untouched. The first start asks for
    coins; Free Play is on from the second start.
  - Records and settings saved by the xemu builds (0.8.x) don't carry over;
    those files stay where they were.

### Fixed

- The Windows package no longer carries windowsarcadeloader's payloads and
  profiles for other arcade systems. Microsoft Defender deleted the 0.8.2
  zip as `Trojan:Win32/Suschil!rfn`
  ([#12](https://github.com/akitaonrails/rea-teknoparrot-sega-series/issues/12)),
  the false positive the Initial D hub hit. Its `components/wal/payloads`
  held 32 freshly built, unsigned payload DLLs and loaders, most of them for
  systems this hub doesn't run. The
  package now builds and ships only `wal_europar.dll` (SEGA Rally 3),
  `wal_ringedge.dll` (SEGA Racing Classic), `wal_segashell.dll` (Daytona
  Championship USA), the 32-bit `wal-loader.exe` and those three systems'
  profiles, all linked with LLD. The README says how to check a download's
  SHA-256 and build attestation. Whether Defender's cloud verdict changes
  can't be tested before the release is published.
- SEGA Racing Classic no longer reads the PC's keyboard, mouse and pads on
  its own. The launcher drives it only through the cabinet's emulated I/O
  board, but the game's DirectInput stayed live, so keys and Steam Input's
  desktop layout (sent while the window has focus) reached the game too,
  the cause of
  [rea-teknoparrot-initial-d-series#32](https://github.com/akitaonrails/rea-teknoparrot-initial-d-series/issues/32)
  in the Initial D hub. The game now gets windowsarcadeloader's DirectInput
  with no devices (`WAL_DINPUT_DISABLE=1`). SEGA Rally 3's profile already
  did this. Daytona Championship USA was already covered: its DirectInput
  is windowsarcadeloader's, holding only the emulated cabinet board, and
  its Sega Shell payload drops the PC's keyboard, mouse and XInput pads.
- A pad that drives now rumbles with the game's vibration, at the force
  feedback strength; before, the vibration went to the wheel's haptic path,
  which a pad doesn't have, and was lost. Wheels keep their force feedback
  ([rea-launcher-sdk#7](https://github.com/akitaonrails/rea-launcher-sdk/issues/7)).

## 0.8.2 - 2026-12-07

### Changed

- Updated bundled Linux Wine runner to GE-Proton 11-17
  ([#9](https://github.com/akitaonrails/rea-teknoparrot-sega-series/issues/9)).
- Switched `flycast`, `flycast-win`, `xemu` and `xemu-win` in
  `packaging/upstream-watch.txt` to platform-specific wildcard patterns so new
  upstream releases match their exact platform archive directly.

## 0.8.1 - 2026-12-06

### Fixed

- SEGA Rally 3 and Daytona Championship USA no longer rock a direct-drive
  wheel (Fanatec CSL DD…) from lock to lock: the games centre the wheel
  themselves, a few hundredths of a second late, and the launcher played
  that as a bare constant force with no damping, which oscillates at any
  strength. The game's force is now smoothed and played over a damper and
  a little friction, stronger on a direct-drive base, as Wanszai's arcade
  wrappers do (rea-launcher-sdk `ffb::Shaping`). README: the direct-drive
  note says to raise the base's own damper, not lower it
  ([#6](https://github.com/akitaonrails/rea-teknoparrot-sega-series/issues/6)).
- Updated rea-launcher-sdk to v0.14.0.

## 0.8.0 - 2026-12-06

### Fixed

- F355 Challenge 2 (Flycast) reads the player's wheel: the launcher writes
  Flycast's arcade mapping for it from `wheel.ini` (steering, accelerator
  and brake as full-axis triggers in the direction they press, the shift
  paddles, Start and Coin) before every start (#7).
- OutRun 2 SP and Crazy Taxi (xemu Chihiro) read a racing wheel: with a
  wheel, `[chihiro.jvs]` is made from its calibrated axes and buttons
  instead of gamepad codes the wheel never sends, only the game's own
  subsection is written, and the wheel is bound to port 1 by its GUID and
  device path at every start (#8).
- OutRun 2 SP SDX (lindbergh-loader) takes its pedals from the
  calibration in `wheel.ini` (shared one included), so a centred pedal
  reads its half and a pedal resting high reads inverted.
- Direct-drive wheels: Force feedback has a new Auto value, the default,
  that plays the game's force at 50 % on a direct-drive base (Fanatec CSL
  DD / GT DD Pro, MOZA, PXN VD, Simucube) and 100 % on others; a strength
  you set is kept on every wheel. README: what to do when a direct-drive
  wheel oscillates (#6).
- SEGA Rally 3, Racing Classic and Daytona: the force feedback strength
  was applied twice (by windowsarcadeloader and again by the launcher), so
  50 % played as 25 % and 150 % as up to 225 %; it is applied once now.

- The hub no longer redraws 60 times a second behind a running game (10
  now), leaving the CPU and an integrated GPU to the game; on Wayland a
  first start measures the screen in pixels, so the Recommended and Steam
  Deck looks are picked for the real screen size (rea-launcher-sdk
  v0.13.0).

### Changed

- Updated rea-launcher-sdk to v0.13.0 (`hub::wheel_map`,
  `feeder::Tuning::direct_drive_gain`, the hub fixes above).

## 0.7.8 - 2026-12-04

### Added

- Racing wheels (`rea-launcher-sdk v0.12.10`): when a racing wheel drives the
  car, the Controls tab now shows its live wheel layout (`Steer`, `Gas`,
  `Brake`, and every cabinet button) with interactive remapping across all 128
  SDL / `DIJOYSTATE2` buttons, steering and pedal axes, and separate USB pedal
  sets or button boxes (`Source::Aux`), saving to `wheel.ini` and forwarding
  remapped paddle buttons to `lindbergh-loader` for OutRun 2 SP SDX.

### Fixed

- Linux / SteamOS: bundled `cabextract 1.11` inside the Linux package
  (`components/bin/cabextract`) and prepended it to session `PATH` so
  `winetricks xact` succeeds on SteamOS and Steam Machine without requiring a
  system `cabextract` package
  ([#5](https://github.com/akitaonrails/rea-teknoparrot-sega-series/issues/5)).

## 0.7.7 - 2026-12-04

### Fixed

- Windows / RingEdge: hardened `wal_ringedge` (`patches/wal/0007`) with
  race-free hot-patch chaining, `HeapAlloc`/`HeapReAlloc` IAT zeroing hooks
  when security software or overlays block `ntdll` hot-patching, native Windows
  NVIDIA GPU detection via `EnumDisplayDevicesW`, and optional
  `WAL_RINGEDGE_MAX_FPS` frame pacing with `SwapBuffers` IAT fallback.

### Changed

- Updated bundled Linux Wine runner from `GE-Proton11-13` to `GE-Proton11-16` ([#4](https://github.com/akitaonrails/rea-teknoparrot-sega-series/issues/4)).

## 0.7.6 - 2026-12-03

### Fixed

- Windows: cabinet drive letters in windowsarcadeloader profiles are now
  redirected in-process (`WAL_DRIVES`), leaving any drive letter already in use
  on the player's PC untouched instead of shadowing it with `DefineDosDevice`,
  and sweeping leftover `DefineDosDevice` mappings on launcher startup and
  session exit (`patches/wal/0006`).
- Windows / RingEdge: bounded PCP service handler threads (64 KiB stacks,
  inline fallback instead of panicking on spawn failure, and throttled poll
  logging) so rapid PCP polling cannot exhaust 32-bit address space in SEGA
  Racing Classic, blocked `amdaemon.exe` `netsh` loopback modifications in
  `wal_alls`, and cleared read-only file attributes inherited from dump folders
  when populating Windows run trees (`patches/wal/0006`).

## 0.7.5 - 2026-11-23

### Changed

- Updated bundled Linux Wine runner from `GE-Proton11-12` to `GE-Proton11-13` (#3).

## 0.7.4 - 2026-11-22

### Fixed

- Upgraded to `rea-launcher-sdk v0.12.7`: automatically falls back to the
  shared `wheel.ini` profile (`%LOCALAPPDATA%\rea\wheel.ini` on Windows,
  `~/.local/share/rea/wheel.ini` on Linux) when no per-launcher `wheel.ini`
  exists.

## 0.7.3 - 2026-11-21

### Fixed

- Upgraded to `rea-launcher-sdk v0.12.6`: `InputService` and `lindbergh_wheel`
  now use `wheel::pick_wheel()` (preferring the haptic HID collection on
  multi-collection wheels like the Fanatec CSL DD), inspect the live post-pump
  axis state when SDL's initial sample arrives all-zero, and prefer a saved
  `wheel.ini` profile in the data folder when present.

## 0.7.0 - 2026-11-21

### Added

- Per-game save mirroring (`saves/<game>/` inside the data folder), kept in
  step with each game's runtime before launch and after exit across Lindbergh,
  WAL, xemu, and Flycast routes.
- Desktop shortcut icon: replaced placeholder icon with custom high-contrast
  256×256 SEGA Arcade Racing artwork embedded in `sega-launcher.exe` and
  bundled with `sega-launcher.desktop` in the Linux package.
- Weekly upstream component watch workflow (`watch-upstream.yml`).

### Fixed

- Read-only `--check` now runs alongside an open launcher without blocking on
  the single-instance lock, and the already-open message mentions Task Manager.

## 0.6.0 - 2026-11-21

### Added

- Games page: short trivia card over the top-right quarter of each game's
  hero art (`HubBackend::blurb`).

### Fixed

- Updated `rea-launcher-sdk` to v0.12.4 so wheel buttons (Start, Coin,
  face buttons) map automatically from `PadMap` and pedals re-guess on live
  axis state (rea-launcher-sdk#3).
- Added `patches/wal/0005-windows-iat-for-readonly-sections.patch` so
  RingEdge titles with read-only `.rdata` always declare an IAT directory on
  Windows.

## 0.5.0 - 2026-11-20

### Added

- Controls: change a button. Choose a row of the pad layout (Gas, Brake,
  a cabinet button), then press the pad button or trigger it should use;
  Reset goes back to the launcher's layout. The layout is saved in the
  data folder's `controls.cfg` and used by the window and `--play` for
  the games the launcher feeds (SEGA Rally 3, SEGA Racing Classic,
  Daytona Championship USA; xemu, Flycast and lindbergh-loader read the
  pad themselves).

### Fixed

- Controls: pressing the pad's buttons to try them on the Controls page
  switched pages (LB/RB) or left it (B). The pad's presses now only light
  up the live check there; press Back and Start together to move through
  the menu with the pad, and "Test the pad" to try the buttons again.
- A PXN wheel (the VD6 and other models with PXN's own USB ID) was
  listed as "Other" and nothing drove the car ("No controller"); it is a
  wheel now.
- Windows: Stop could report a game as having ended normally when the
  launcher had to end it.
- Linux: gamescope's WSI layer is now kept out of every game, not only
  the windowsarcadeloader ones (the gamescope 3.17 crash on NVIDIA +
  Wayland fixed in 0.4.0).
- Windows: removed the two unused WAL profile files with colons in their
  names (`SegaRally2Resolution-4:3.cfg`, `SegaRally2Resolution-16:9.cfg`)
  from the Windows zip so extraction succeeds cleanly (#1).
- Windows: WAL's `winhost` and `linkfarm` now handle dumps on mapped network
  drives and UNC shares cleanly (directory symlink with `read_dir`
  verification, falling back to mirroring with a notice), and propagate
  non-zero game exit codes and `crash:` lines from `wal-<system>.log`
  instead of masking crashes as `exit code: 0` (#2, rea-launcher-sdk#2).

### Changed

- Updated rea-launcher-sdk to v0.12.2.

## 0.4.1 - 2026-11-19

### Fixed

- Chihiro games (OutRun 2 SP Special Tours and Crazy Taxi High Roller) now
  pre-bind your gamepad in `xemu.toml` (`[chihiro.jvs]` on Port 1: Start,
  Back for coin, left stick to steer, triggers for gas/brake, shoulders for
  gears / drive-reverse, Y for view change, A for jump) instead of leaving
  xemu's keyboard-only JVS defaults.
- `xemu.toml` now writes a valid `display.window.startup_size` enum value
  (e.g. `2560x1920` for 4K) instead of `2880x2160`, clearing xemu's startup
  config error.

## 0.4.0 - 2026-11-19

### Added

- OutRun 2 SP Special Tours and Crazy Taxi High Roller (Sega Chihiro) are now
  playable on Linux and Windows through Tovarichtch's xemu Chihiro fork
  (`Playtest-v2`, GPL-2.0). The launcher packs each extracted dump into a FATX
  netboot image in its runtime folder, configures the Chihiro BIOS and
  network firmware from your BIOS folder, and maps your render resolution,
  steering lock and force-feedback strength into `xemu.toml`.

### Fixed

- SEGA Rally 3, SEGA Racing Classic and Daytona Championship USA no longer
  close right after opening on NVIDIA + Wayland desktops: the launcher sets
  `DISABLE_GAMESCOPE_WSI=1` on Linux so 32-bit DXVK presents cleanly through
  gamescope instead of hitting gamescope 3.17's `SyncobjFdToHandle` crash.
- F355 Challenge 2 now honours your Game resolution setting in Flycast
  (scaled in 4:3 up to 2880x2160 with 16x anisotropic filtering) instead of
  staying at 640x480.
- The Play and Settings buttons no longer overlap "Your games" and the game
  tiles when F355 Challenge 2 is selected.

## 0.3.0 - 2026-11-18

### Fixed

- Play before ever opening Settings no longer starts the game at
  3840x2160: the recommended look for your screen is decided the first
  time a game's settings are read. On the command line on Linux, where the
  screen isn't known, `--play` uses the look for 1920x1080 for that run
  without saving it, and `--set` saves only the options you gave, so the
  window still decides the look from your real screen; on Windows the
  command line asks Windows for the screen.
- A setting the launcher can't read (`fullscreen = off # mine`) stays as
  you wrote it; saving another setting no longer replaces it with the
  default. A look you moved away from no longer stays in the file, and a
  picture flag (`--set src --render 1280x720`, also after `--look`) makes
  the look Custom, as a picture row in the window does. A settings file or
  `launcher.cfg` that can't be read is never overwritten, and saving writes
  only what changed.
- `launcher.cfg` starting with a byte-order mark no longer loses its first
  game folder; its comments and other lines are kept on save.
- On Linux a game no longer outlives a launcher that was killed, and the
  launcher never signals processes that aren't the game's.
- A game folder in your list that isn't there (an unplugged drive) no
  longer stops the games; a library folder that holds the launcher's own
  data folder (`--library ~`) no longer makes the games' saves and the
  Wine prefix read-only.
- Each start takes a free block of windowsarcadeloader's ports (from
  38000): the Initial D launcher's games and these no longer collide.
- `--no-input` no longer makes windowsarcadeloader's games quit at once.
- Windows: Stop asks every window of the game's processes to close; a
  failed hand-over of the game to the launcher's job no longer stops the
  game, and programs it starts at once can't escape the job; a read-only
  file in a game folder no longer breaks the next start; a real file the
  game wrote in its runtime folder is refused with a message instead of
  overwritten.
- Every error is also written to `launcher.log`; a game that stopped with
  an error names its own `session.log`; paths are shown with the system's
  separator; `~` works in typed paths on Windows.
- The loader's files in the runtime (`lindbergh.ini`, the profile layer,
  Flycast's `emu.cfg`) are written as whole-file swaps: a crash never
  leaves half a file.
- Command line: `--check <game>` reports only that game (its unknown
  builds, its exit code); `--list` works while the window is open, and
  `--list --library <folder>` takes the lock like any command that saves;
  `--set <game>` without options is refused instead of doing nothing;
  `--game <game>` works as `--set`'s old name, as the settings files'
  heading said (it now names `--set` and `--play`); `--input-script` is
  refused for OutRun 2 SP SDX and F355 Challenge 2, which read their
  controls themselves.
- A download cut short while building the packages no longer breaks every
  later build.

### Added

- A pad works the launcher's window: d-pad or left stick to move, A to
  choose, B to go back, Start to play, Y for Settings, the shoulder buttons
  change tabs. While a game runs the pad is the game's.
- On Windows the Screen size, Upscaler, Sharpness and Full screen rows are
  shown greyed out with the reason (they are for gamescope on Linux)
  instead of hidden.
- A game that closes by itself within seconds of its start says so, with
  the lines of its log that tell why.

### Changed

- Updated rea-launcher-sdk to v0.10.0: the window, the command line, the
  library scan, the runtime folder, the game's processes and the input
  thread are now the SDK's TeknoParrot hub modules, shared with the
  Initial D, Nintendo and Wangan launchers. The window looks the same.
- The Barlow typefaces are inside the program; the packages no longer
  carry a `components/fonts` folder.

## 0.2.0 - 2026-11-17

### Added

- F355 Challenge 2 (twin) starts on Linux in Flycast 2.7, which the Linux
  package now carries. The cabinet's two linked boards run in one window:
  the second board, which draws the race, gets the screen, and the main
  board runs out of sight and reads the controls. The launcher packs the
  game's chips into the archive Flycast reads, links `f355bios.zip` from your
  BIOS folder, and keeps the cabinet's memory (records, operator settings)
  in the game's runtime folder.
- When F355's boards fail to find each other at boot (a known Flycast
  problem), the launcher notices and starts the game again by itself. It
  also runs both boards on one group of matching CPU cores, which makes that
  failure rarer on CPUs with two kinds of cores.
- F355 Challenge 2 also starts in the Windows version, which now carries
  Flycast 2.7's Windows build. Only the second board's window shows (full
  screen by default, as the Full screen setting says); the main board's
  window is hidden. Closing the game's window ends both boards, and the
  records are saved first. The Windows version also restarts a hung boot
  and keeps both boards on one group of matching cores.
- Closing F355's window (or gamescope's) ends the game and saves the
  records, on both systems. A stop asks the main board first, so it saves
  before the rest closes.

### Changed

- One BIOS folder for every game that needs one (`bios` in `launcher.cfg`,
  `--bios <folder>`): the Chihiro files and F355's `f355bios.zip`, also found
  in a `chihiro`, `dc` or `naomi` folder inside it, as EmuDeck keeps them.
  The `chihiro_bios` key and `--chihiro-bios` flag from 0.1.0 still work.
- A stopping game gets 10 seconds, up from 8, to save and quit before the
  launcher ends it.

## 0.1.0 - 2026-11-16

### Added

- The Linux package carries lindbergh-loader, built from its pinned commit,
  so OutRun 2 SP SDX's first Play no longer needs docker, podman or git.
- The Linux package carries Microsoft's DirectX June 2010 runtime for
  winetricks' `xact`, so SEGA Rally 3 and SEGA Racing Classic start the first
  time without a download.

- One launcher for six Sega arcade racers on TeknoParrot dumps: OutRun 2 SP
  SDX, OutRun 2 SP Special Tours, Crazy Taxi High Roller, SEGA Rally 3,
  SEGA Racing Classic and Daytona Championship USA, each known by the
  SHA-256 of its main file.
- SEGA Rally 3 and SEGA Racing Classic in windowsarcadeloader under the
  bundled GE-Proton, with the launcher feeding the cabinet's controls and
  playing the force feedback: full races verified.
- OutRun 2 SP SDX in lindbergh-loader (shipped in the Linux package), with the
  cabinet check skipped so it gets past "Initializing the drive board": full
  race verified. A wheel found before the start is written into
  lindbergh-loader's controls (steering and pedal axes, player 1).
- Daytona Championship USA in windowsarcadeloader, with a `segashell`
  profile written for this launcher (`patches/wal/0004`: the game's Shell
  protocol, its force feedback helper): full race verified.
- F355 Challenge 2 (MAME set `f355twn2`) is found and listed; it can't
  start yet (Flycast's two linked boards are still being brought up).
- Wheel options per game: steering lock (270° by default, as the cabinets)
  and force feedback strength; a sequential shift drives SEGA Racing
  Classic's H lever, and one button walks through its four views.
- A game's settings start from the recommended look for your screen, saved
  the first time the window shows them.
- Looks (Original, Recommended, Steam Deck), the option table for every
  setting (`--help`, settings files, the window), `--list`, `--check`,
  `--set`.
