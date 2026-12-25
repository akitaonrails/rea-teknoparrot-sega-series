# Contributions back

Fixes found while building this launcher that the community lacks, drafted
for PCGamingWiki, upstream projects, ProtonDB or the WineHQ AppDB
(`sdk/docs/playbooks/contribute-back.md`). These are public posts under the
owner's name: agents only draft them here; the owner reviews and posts.

**Every fix of our own gets a row here**: each `docs/RESEARCH.md` row
decided as **Our own** cites its draft id (C1, C2, …), and each byte patch,
hook or preload library the launcher ships has one. A fix not verified in
the real game yet stays a draft with status "needs verification". When a
fix can't be shared, the RESEARCH.md row says `no draft: <reason>` instead.
`sdk/scripts/launcher-check` (rule `own-fix-draft`) checks this.

| Id | Finding | Target (page or project) | Evidence | Status |
|---|---|---|---|---|
| C1 | `--input-pipe` for windowsarcadeloader's launcher: a frontend feeds the virtual stick on stdin and reads the force feedback outputs on stdout | aderumier/windowsarcadeloader (pull request) | `patches/wal/0001`; races in SEGA Rally 3, SEGA Racing Classic, Daytona driven through it | draft |
| C2 | windowsarcadeloader's Windows host build (`crates/winhost`): its run on Windows itself, no Wine | aderumier/windowsarcadeloader (pull request) | `patches/wal/0003`; built for x86_64-pc-windows-gnu, not yet run on Windows | needs verification |
| C3 | Daytona Championship USA profile (`segashell`): the game's DYT Shell protocol, the InpWrapper force feedback helper, the security challenge switched off | aderumier/windowsarcadeloader (pull request) | `patches/wal/0004`; races verified headless (docs/RUNTIME_NOTES.md) | draft |
| C4 | Linux case-insensitive `boot.id` XBE lookup, Chihiro DIMM RAM disc speed (`devtime=0`), `XBASED_DATA_DIR` override, and `--input-pipe` driving + force-feedback protocol | crazyriddler/xbased (pull request) | `patches/xbased/0001`; OutRun 2 SP Special Tours and Crazy Taxi High Roller verified headless at 4x Vulkan + FSR1 with live motor-board FFB (docs/RUNTIME_NOTES.md) | draft |
| C5 | Windows PE `VS_VERSION_INFO` + `asInvoker` manifests, Per-Monitor V2 DPI awareness, 4Kn `FILE_FLAG_NO_BUFFERING` stripping on redirected files, and RingEdge offscreen FBO supersampling redirect | aderumier/windowsarcadeloader (pull request) | `patches/wal/0010`; all 5 PE files verified with `VS_VERSION_INFO`, `drive` 512-byte `OVERLAPPED` I/O verified under Wine, RingEdge FBO redirect verified headless | draft |

## Drafts

One section per id: the text ready to paste, the exact executable it
applies to (SHA-256, version), and a citation of this repository. Never
attach or link game files.

### C1, C2, C3: pull requests to windowsarcadeloader

One pull request each, from the patches as they are in `patches/wal/` (they
apply in order on commit `4f42c6d`):

> **Title:** Add `--input-pipe`: a frontend drives the game from stdin
>
> A launcher that reads the player's devices itself (wheels with a steering
> lock, pads with its own layout) can drive any game through
> `arcade-launcher run … --input-pipe`: it writes
> `p<N> <buttons hex> <lx> <ly> <rx> <ry> <accel> <brake>` lines, `quit`
> ends the game, and the game's outputs (force feedback, lamps) come back on
> stdout as `out <player> <id> <value>`. Implies `--no-input`. Used by
> https://github.com/akitaonrails/rea-teknoparrot-sega-series.

> **Title:** Daytona Championship USA (segashell)
>
> A profile for Daytona Championship USA New Season Edition: the Shell's
> `dyt` protocol (cabinet configuration and credits on launch), the Shell's
> `InpWrapper.exe` force feedback helper emulated (`daytona` byte format, the
> same as SEGA Rally 3's), and the Shell's security challenge switched off
> as for Transformers. Verified headless: attract, coins, start, menus and
> races with steering, gas and brake. Not verified: the view and gear
> buttons (races in automatic).

The Windows host (C2) waits for a run on real Windows before it is offered.

### C4: pull request to xbased

From `patches/xbased/0001-rea-launcher-chihiro-and-input-pipe.patch` (applies on commit `726d76e026f5cb64ab656ba5bece5db219026282`, tag `v1.3.1`):

> **Title:** Chihiro: case-insensitive Linux `boot.id` lookup, fast DIMM disc timing, and `--input-pipe`
>
> Three small fixes found while testing extracted Sega Chihiro dumps on Linux, plus an optional launcher pipe:
> 1. `nc_fold_xbe_path` (`native/core/fold_image.c`): `boot.id` in OutRun 2 SP Special Tours names `\OUTRUN2.XBE` in upper case while extracted dumps on Linux often have `outrun2.xbe` in lower case; walk path segments with `strcasecmp` when `stat` misses so passing the directory path works on case-sensitive filesystems.
> 2. `nc_io_title_disc_fast` (`native/kernel/io.c`): Chihiro cabinets run from DIMM RAM rather than an Xbox optical DVD drive; defaulting Chihiro titles to fast disc timing avoids a >20 s black-screen stall when Crazy Taxi High Roller streams `Media/bank*.mdl` into attract mode.
> 3. `--input-pipe` (`native/app/input_pipe.c`) and `XBASED_DATA_DIR`: lets an arcade frontend feed calibrated multi-device wheels/pedals on stdin (`p1 <buttons hex> <lx> <ly> <rx> <ry> <accel> <brake>`, `quit`) and read Chihiro motor-board spring, constant-torque, and damper outputs on stdout (`out 0 <id> <val>`). Used by https://github.com/akitaonrails/rea-teknoparrot-sega-series.

### C5: pull request to windowsarcadeloader

From `patches/wal/0010-windows-dpi-unbuffered-io-glscale-and-pe-metadata.patch` (applies on commit `4f42c6d` after `0001..0009`):

> **Title:** Windows: PE version resources, Per-Monitor V2 DPI awareness, 4Kn unbuffered I/O compatibility, and RingEdge FBO supersampling
>
> Four Windows runtime and packaging fixes:
> 1. Embed `VS_VERSION_INFO` resources (and `asInvoker` manifests on `.exe` targets) via `windres` across `winhost`, `loader`, and payload DLLs so unsigned PE artifacts carry standard file metadata.
> 2. Enable Per-Monitor V2 DPI awareness (`SetProcessDpiAwarenessContext(-4)`) in `payload-common::start` before window creation so Windows display scaling (125%, 150%, 200%) does not virtualize backbuffers downward.
> 3. Strip `FILE_FLAG_NO_BUFFERING` (`0x20000000`) on redirected non-device file opens in `drive.rs` while keeping `FILE_FLAG_WRITE_THROUGH`, allowing 512-byte backup I/O to succeed on native 4Kn (4096-byte logical sector) NVMe SSDs.
> 4. Redirect `glBindFramebuffer(GL_FRAMEBUFFER, 0)` to the supersampled offscreen framebuffer in `payload-ringedge` (`glscale.rs`, `cg.rs`) when `WAL_RINGEDGE_GL_SCALE` exceeds the output window size. Used by https://github.com/akitaonrails/rea-teknoparrot-sega-series and https://github.com/akitaonrails/rea-teknoparrot-initial-d-series.
