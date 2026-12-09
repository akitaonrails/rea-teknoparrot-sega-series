# Research

What the community already made for these six games, what the launcher
takes from it, and why. Findings from the game folders themselves (read in
place, never copied) are in section 3; what ran is in
[RUNTIME_NOTES.md](RUNTIME_NOTES.md).

The player's dumps are TeknoParrot-style folders (one game each, as the
TeknoParrot community distributes them), identified by the SHA-256 of their
main file (`crates/sega-core/src/catalog.rs`).

## 1. The games and their hardware

| Game | Board | Main file | What runs it |
|---|---|---|---|
| OutRun 2 SP SDX (2006) | Sega Lindbergh Yellow (Linux, x86) | `or2g/disk0/Jennifer/Jennifer` (ELF) | lindbergh-loader, natively |
| OutRun 2 SP Special Tours (2004) | Sega Chihiro (Xbox-based) | `outrun2.xbe` | xbased (`crazyriddler/xbased`, `patches/xbased/0001`, Our own: C4), opened directly from the read-only dump folder |
| Crazy Taxi High Roller (2003) | Sega Chihiro | `ctx_ac[r].xbe` | xbased (`crazyriddler/xbased`, `patches/xbased/0001`, Our own: C4), opened directly from the read-only dump folder |
| SEGA Rally 3 (2008) | Sega Europa-R (Windows XP PC) | `Rally/Rally.exe` (32-bit) | windowsarcadeloader under Wine |
| SEGA Racing Classic (2009) | Sega RingWide (Windows Embedded) | `d1a.exe` (32-bit) | windowsarcadeloader under Wine |
| F355 Challenge 2, twin (2001) | Sega NAOMI (cartridge, MAME set `f355twn2`, unzipped) | `epr-23399.ic22` | Flycast: the set packed into a stored zip by the launcher, `f355bios.zip` from the player's BIOS folder |
| Daytona Championship USA NSE (2019) | Sega PC with the Sega Shell | `Sega/Daytona/Daytona.exe` (32-bit) | windowsarcadeloader with a `segashell` profile of our own (Our own: C3) |

## 2. Community projects

| Project | What it does for these games | Licence | Maintained | Decision |
|---|---|---|---|---|
| [lindbergh-loader](https://github.com/lindbergh-loader/lindbergh-loader) | Runs Lindbergh ELFs on Linux: JVS, drive board (force feedback through SDL), EEPROM, SRAM, OutRun's ranking paths, `SKIP_OUTRUN_CABINET_CHECK` | CC BY-NC-SA 4.0 | yes (2026) | **bundled** in the Linux package, built from the pinned commit (owner decision D4) |
| [windowsarcadeloader](https://github.com/aderumier/windowsarcadeloader) | Payload DLLs that play each cabinet's I/O board, dongle and network under Wine; profiles `europar/sega-rally-3` and `ringedge/sega-racing-classic` rated "works (user: 100%)"; the `segashell` system (Showdown, Transformers) | GPL-3.0 | yes, daily (2026-11) | **bundled**, built from a pinned commit with `patches/wal` |
| [Cxbx-Reloaded](https://github.com/Cxbx-Reloaded/Cxbx-Reloaded) | Xbox/Chihiro HLE emulator, Windows only; Chihiro support needs the media board ROM and three base-board EEPROMs from MAME's `chihiro` set | GPL-2.0 | yes (CI 2026-04) | **candidate** for the Chihiro pair: runs under GE-Proton's Wine with DXVK's `d3d9` and vkd3d beside it, reaches SEGABOOT; blocked on the board files (section 4) |
| TeknoParrot's `cxbxr` build | A patched Cxbx-Reloaded fork (`/fs`, `/win`, `beta.ini`) | none published | yes | not used yet: the same board files, no licence to bundle |
| TeknoParrot core (`TeknoMacaw.exe`, `TeknoParrot.dll`) | Daytona Championship USA, SEGA Rally 3, SEGA Racing Classic in TeknoParrotUI | closed, no licence | yes | **not usable**: VMProtect refuses to run under Wine ("Sorry, this application cannot run under a Virtual Machine") on bare metal; we never bypass a protection |
| [GE-Proton](https://github.com/GloriousEggroll/proton-ge-custom) | The Wine windowsarcadeloader runs games with (its DXVK and vkd3d too) | mixed free licences (Wine LGPL-2.1+) | yes | **bundled** in the Linux package, pinned by SHA-256 |
| [winetricks](https://github.com/Winetricks/winetricks) | windowsarcadeloader installs native XACT/XAudio2 with it (the RingWide sound thread crashes on Wine's own) | LGPL-2.1+ | yes | **bundled**, pinned |
| [FFBArcadePlugin](https://github.com/Boomslangnz/FFBArcadePlugin) (Boomslangnz) | Force feedback for many TeknoParrot games through a DLL in the game folder | GPL-3.0 | moved to the closed FFBlaster | not used: windowsarcadeloader plays the games' force feedback itself (`out` lines), and lindbergh-loader the drive board |
| [Flycast](https://github.com/flyinghead/flycast) | Dreamcast/NAOMI emulator; runs multiboard NAOMI games (F355 Twin and Deluxe) as one process per board, linked by shared memory; boot sometimes hangs at "being named..." (flycast#1909, #1630, open) | GPL-2.0 | yes (2.7, 2026) | **bundled** (its Linux AppImage, pinned) for F355; the launcher shows only the slave board, restarts a hung boot and pins the boards to alike cores (RUNTIME_NOTES). Its Windows build starts slaves by its own path (`GetModuleFileNameW`), so there the launcher hides the master's window instead, and reads the boards' log from Flycast's `LogServer` (UDP) |
| [xemu Chihiro fork](https://github.com/Tovarichtch/xemu) (Tovarichtch) | Low-level Sega Chihiro emulation (V850 media board, AN2131, JVS, network board, Sega 838 drive-board FFB); runs FATX `.bin` netboot images natively on Linux and Windows | GPL-2.0 | yes (`Playtest-v2`, 2026) | superseded by `xbased`: required 6 MAME Chihiro BIOS/EEPROM files, ~880 MiB FATX `.bin` repacking, per-device JVS axis config generation, and rendered Crazy Taxi High Roller `.mvs` attract movies black |
| [xbased](https://github.com/crazyriddler/xbased) (crazyriddler) | QEMU-free native Xbox and Sega Chihiro emulator (x86-32 to x86-64 translator, reimplemented Xbox kernel, Vulkan HLE renderer up to 8x + FSR1, HLE Chihiro media board, JVS, auto Free Play NVRAM, and Sega 838 motor-board force feedback); opens extracted dump folders directly `O_RDONLY` with zero BIOS files | GPL-3.0-or-later | yes (`v1.3.1`, 2026-12) | **bundled** (Linux and Windows, built from pinned commit `726d76e` with `patches/xbased/0001`, Our own: C4) for OutRun 2 SP Special Tours and Crazy Taxi High Roller |

## 3. What the games' own files say

- **OutRun 2 SP SDX**: the dump is the cabinet's disks (`or2g/disk0`, `disk1`…);
  `Jennifer/Jennifer` is a TeknoParrot-modified ELF (its CRC32 is not in
  lindbergh-loader's clean list, so the loader warns "not Clean"; it runs).
  The game reads `/home/disk0/...`, which lindbergh-loader turns into `..`
  from the game's folder, so the runtime mirrors `or2g/disk0` with
  `Jennifer` (and its `rankingdata`, `recordedata`) as real folders.
- **SEGA Rally 3**: `Rally/config.ini` holds the operator settings (free
  play, language, cabinet type, graphics); windowsarcadeloader overrides
  free play and resolution through its environment. `Rally/` is written
  to, so the runtime keeps it as a real folder.
- **SEGA Racing Classic**: `d1a.ini` describes the RingWide hardware
  check; windowsarcadeloader answers it. The 4-speed H lever is four held
  switches on the JVS board (profile `native_map`).
- **Daytona Championship USA**: a Sega Shell PC: `Sega/shell/Shell.exe`,
  `InpWrapper.exe`, the game in `Sega/Daytona`, settings in `Sega/ShellData`
  and `Sega/GameData`. TeknoParrotUI's (GPL-era, decompiled locally)
  `Daytona3` input writes Start, shift up/down, coin, gears 1–4 and the four
  view buttons as bits, wheel/gas/brake as bytes, into the
  `TeknoParrot_JvsState` shared memory.
- **Chihiro games**: XBE plus `Media/`, `boot.id` (makes Cxbx boot SEGABOOT
  first), small `firmware*.bin` files that are not the media board ROM.

## 4. Chihiro board files

Cxbx-Reloaded (upstream and TeknoParrot's) aborts without these, looked up
in `EmuMediaBoard/` (MAME `chihiro` BIOS set, MAME SHA-1):

| File | Size | SHA-1 |
|---|---|---|
| `fpr21042_m29w160et.bin` (media board ROM; MAME's alternative `fpr-23887_29lv160te.ic4` has the same size) | 2 MiB | `a13cf9c5cdfe8605d82150b7573652f419b30197` |
| `Chihiro/ic10_g24lc64.bin` | 8 KiB | `3ababd4334d8d57abb22dd98bd2d347df39648d9` |
| `Chihiro/pc20_g24lc64.bin` | 8 KiB | `82dad6e2a75bab4a4840dc6939462f1fb9b95101` |
| `Chihiro/ic11_24lc024.bin` | 128 B | `cc03a0650bfac4bf6cb66e414bbef121cba53efe` |

Cxbx writes into all of them (region byte at `ic10` 0x1F00), so the
launcher will copy them into its runtime, never link them. The player's
BIOS folder (2026-11-15) held the media ROM (`fpr-23887`), SEGABOOT's two
partitions and the Xbox BIOS, but not the three EEPROMs.

## 5. Wheels and force feedback

| Game | Who reads the wheel | Force feedback |
|---|---|---|
| SEGA Rally 3, SEGA Racing Classic | the launcher (SDL), fed to windowsarcadeloader's `--input-pipe` (`patches/wal/0001`) | windowsarcadeloader's `out` lines (constant, centring, rumble), played by the launcher on the wheel through SDL, scaled by the player's strength |
| OutRun 2 SP SDX | lindbergh-loader itself (SDL: `controls.ini`) | lindbergh-loader's drive board emulation (SDL haptics) |
| Daytona Championship USA | the launcher, through windowsarcadeloader's input pipe (the board is a DirectInput "SEGA IO Controller") | the Shell's InpWrapper helper, emulated by the payload: parallel-port bytes (strength and direction, SEGA Rally 3's encoding) become `out` lines |
| Chihiro (OutRun 2 SP Special Tours, Crazy Taxi High Roller) | the launcher (SDL, calibrated `wheel.ini` including split-USB pedals), fed to `xbased --input-pipe` (`patches/xbased/0001`, Our own: C4) | xbased's Chihiro motor-board forces (`nc_wheel_force`: spring, constant torque, damper) emitted as `out 0 2`, `out 0 1`, `out 0 3` lines and shaped by the launcher (`Shaping::DIRECT_DRIVE` / `GEARED`, 50% default on direct-drive bases) |

Steering lock defaults to 270°, the cabinets' (SDK `SteeringLock::DEFAULT`).

### 5.1 Why a direct-drive base oscillated (#6), and how Wanszai's wrappers shape force feedback

Tags: **[C]** confirmed from code, **[I]** inferred, **[U]** unknown. No
CSL DD and no Windows machine were available: nothing below was seen on
the real wheel.

**Our path, SEGA Rally 3 and Daytona Championship USA [C]**
(windowsarcadeloader `payload-common/src/port_ffb.rs` at our pin, SDK
`wal.rs`, `feeder.rs`, `sdl/haptic.rs` at v0.13.0):

- The game writes one byte per force change to its parallel port (SR3:
  port 0x1020, Daytona through the Shell's InpWrapper: 0x378): a 4-bit
  magnitude, 15 steps, and a direction bit. The payload samples the byte
  every 4 ms and sends `out 0 1 <±10000>` (a constant force) on change.
  It never sends a spring, damper or friction for these games.
- The launcher read that line, scaled it by the strength and played it as
  an SDL constant force (autocentre off, gain 100); the damper effect only
  followed a game's spring output (none here) and friction was never set.
  So the wheel got a bare constant force, nothing else.
- The game's force is its reaction to the steering *it read*: the
  centring is closed through the launcher's 4 ms read, the pipe, the
  game's 60 Hz frame, the 4 ms sampler and the pipe back: about 15–35 ms
  [I]. A spring that acts that late, with no damping, feeds energy into
  the wheel on every swing, at any strength [I: the plant model in the
  SDK's `ffb` tests, with assumed CSL DD numbers, rocks lock to lock at
  25, 50 and 100 %]. The cabinet's geared motor and heavy column damped
  it (the same model is still with cabinet numbers). The 270° lock on a
  1080° base makes the centring 4× stiffer, which makes it worse but is
  not the cause.

**Wanszai's Daytona USA 2 0.0.18 (PC, `daytona2.exe`, studied with rizin
on a scratch copy; its Scud Race build has the same `ffb2.c`) [C unless
tagged]:**

- Two models (menu FFB MODE): LEGACY plays the emulated drive board;
  MODERN computes forces from the car (self-aligning torque, drift, kerbs,
  impacts...).
- A haptic thread at 500 Hz (period 2 ms), backed off to 250 Hz when an
  update costs too much; constant updates are spaced at least 4× their
  average cost apart.
- LEGACY: the board's centring command is played by default as a
  constant force computed in the haptic thread from the wheel position
  read that tick (`ffb_legacy_spring=const`; log: "centring is emulated as
  a constant force proportional to -steer * spring";
  `ffb_legacy_k_spring` 1.0), plus a damper (`ffb_legacy_damper` 0.05).
  So the centring loop is closed at 500 Hz in the wrapper, never through
  the game's frame. `ffb_legacy_spring=effect` uses the device's spring
  instead.
- MODERN profile defaults (knob table `prof.*` with min/max, defaults in
  `reference_gains`): damper 0.05 stopped → 0.30 at 200 km/h
  (`damper_lo/hi/kmh`; the menu's `damping` 0.5 scales it [I]), friction
  0.04, centre 0.1, impact max 0.9 decaying in 0.12 s, drift max 0.45 with
  a deadband of 16 (the drift rate's units [I]), max force 1.0.
- Slew limit on the constant force: `slew_rate[]` = 8, 16, 40 full
  scales a second, chosen by the `slew` setting (default 1: 16, a full
  swing in about 60 ms); `dt` clamped to 0.25 s; the result clamped to
  ±max force.
- Re-sent only on change: the constant force when it moves by more than
  0.002 of full scale (else again after 100 ms); damper and friction when
  they move by more than 5 %. Level = force × −32767 (SDL's direction
  convention), negated by Invert. Everything stops after 400 ms without a
  game field.
- A "gate" holds the force to 30 % of full scale for 0.5 s after some
  state changes (its trigger [U]).

**What we take [I]:** we cannot move the game's centring into our thread
as LEGACY does (the port byte is the sum of everything the game wants), so
the fix keeps the game's force and does what MODERN does around it: a 16
full-scale/s slew, friction 0.04, and a damper always under it — 0.05 on
geared wheels, 0.30 (Wanszai's top-speed value) on direct-drive bases,
both scaled with the strength (SDK `ffb::Shaping`, v0.14.0). No centre
deadband: the wrappers have none on centring, and the game's own 15 steps
already leave about ±9° of the 270° lock with no force. Unknown [U]: the
CSL DD's damper scaling under DirectInput, its own default damping, and
the real latency on Windows.

## 6. Owner decisions

| # | Decision | Date |
|---|---|---|
| D1 | **DRM exception**, as for the Initial D launcher: maintained community loaders that answer the cabinets' keychips, security boards and I/O boards (lindbergh-loader, windowsarcadeloader, Cxbx-Reloaded) are approved. The launcher writes no crack, never ships or points to game files. | 2026-11-14 |
| D2 | Open loaders where they make sense, TeknoParrot's binaries allowed where needed; every game tested properly. | 2026-11-14 |
| D3 | TeknoParrot's core refuses Wine (VMProtect VM check); we don't bypass it. Daytona gets a windowsarcadeloader `segashell` profile of our own, offered upstream. | 2026-11-15 |
| D4 | lindbergh-loader ships prebuilt in the Linux package (unmodified, free of charge, with its CC BY-NC-SA 4.0 licence) instead of being built on the player's machine. | 2026-11-16 |
| D5 | Microsoft's DirectX June 2010 redistributable (about 95 MB) is bundled for winetricks' `xact`, so the first start of SEGA Rally 3 and Racing Classic works offline. | 2026-11-16 |

Defaults taken without a separate decision (as in the Initial D launcher;
the owner can change them): GPL-3.0-or-later, since windowsarcadeloader,
which the package bundles, is GPL-3.0; original illustrations for the
window rather than official art.
