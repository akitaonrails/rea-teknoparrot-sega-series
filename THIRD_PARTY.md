# Third-party components and credits

Nothing from the games is in this repository or its packages. The player
points the launcher at their own dumps; the launcher reads them in place,
read-only.

## Components the launcher uses

| Component | What it does here | Licence | How it reaches the player | Pin |
|---|---|---|---|---|
| [windowsarcadeloader](https://github.com/aderumier/windowsarcadeloader) (aderumier) | Runs SEGA Rally 3 and SEGA Racing Classic (under Wine on Linux; on Windows through its Windows host build, `patches/wal/0003`): plays each cabinet's I/O board, security and force feedback (owner decision D1, `docs/RESEARCH.md`) | GPL-3.0 | built from source with `patches/wal` (`scripts/build-components.sh wal`), inside both packages | commit `4f42c6d86ddaaa9d2e4e8c21e0046bb3027b111d` |
| [lindbergh-loader](https://github.com/lindbergh-loader/lindbergh-loader) | Runs OutRun 2 SP SDX (Sega Lindbergh Linux build) natively: JVS, security board, drive board, resolution | CC BY-NC-SA 4.0 (non-commercial, attribution, share-alike: shipped unmodified and free of charge, with its licence, by owner decision D4) | built in an ubuntu:22.04 container (`scripts/build-components.sh lindbergh`, the workflow's `lindbergh` job), inside the Linux package | commit `0af606d845b70339c335785c0eba68b47b78df3c` |
| SDL 3.2.26, SDL_ttf 3.2.2, SDL_image 3.2.4, FAudio 25.11 (32-bit) | lindbergh-loader's dependencies, built with it | zlib | same build | release tags |
| Ubuntu 22.04 i386 libraries (freeglut, libstdc++5, libXmu, libXi, libGLU, libXt, libSM, libICE, libbsd, libmd) | 32-bit libraries the Lindbergh games load that current desktops lack | their own: MIT/X11 (freeglut, libXmu, libXi, libXt, libSM, libICE), SGI Free Software B (libGLU), GPL-2 with the libstdc++ runtime exception (libstdc++5), BSD (libbsd, libmd); each package's `copyright` file ships in `licenses/lindbergh-libraries/` | copied out of the same build container | Ubuntu 22.04 archive; the exact package versions of each build are in `licenses/lindbergh-libraries/VERSIONS.txt` |
| libssl/libcrypto 0.9.7, libopenal.so.0 | Libraries Lindbergh games link against | OpenSSL/SSLeay licence (libssl, libcrypto), LGPL-2 (OpenAL) | from lindbergh-loader's `libs/` in the same build; the licence texts ship in `licenses/lindbergh-libraries/` | same commit; OpenSSL's text from tag `OpenSSL_0_9_7m`, sha256 `81d5872403d0f080f0e2ba0ff305023eab07245691704e93b6bd1b144a20d9e1` |
| [Flycast](https://github.com/flyinghead/flycast) 2.7 (flyinghead) | Runs F355 Challenge 2 (Sega NAOMI): both linked boards (on Linux the launcher's program starts each one; on Windows the launcher hides the master's window) | GPL-2.0 (its `LICENSE` ships as `licenses/Flycast-LICENSE.txt`) | Linux package: the official AppImage, unpacked (`scripts/build-components.sh flycast`), with the libraries the AppImage carries; Windows package: the official Windows build's `flycast.exe` (`flycast-win`) | `flycast-x86_64-2.7.AppImage` sha256 `5b9f8a636a6acb8446bc78fe96650d8cb8233ac9f8ce69665dab3f39a1cbaae1`; `flycast-win64-2.7.zip` sha256 `7edf489ba6b3053703a18ce8233767eb71a2d89e4bda0421b312c2167a739161`; licence from tag `v2.7`, sha256 `8177f97513213526df2cf6184d8ff986c675afb514d4e68a404010521b880643` |
| [xbased](https://github.com/crazyriddler/xbased) `1.3.1` (crazyriddler) | Runs OutRun 2 SP Special Tours and Crazy Taxi High Roller (Sega Chihiro) directly from their read-only folders, with no Chihiro BIOS files or FATX repacking: native x86-32 to x86-64 translator, reimplemented Xbox/Chihiro kernel, Vulkan HLE renderer, and Chihiro JVS + motor-board force feedback over `--input-pipe` | GPL-3.0-or-later (its `COPYING` ships as `licenses/xbased-LICENSE.txt`; its third-party library notices ship in `licenses/xbased-libraries/`) | built from source with `patches/xbased` (`scripts/build-components.sh xbased` and `xbased-win`), inside both packages | commit `726d76e026f5cb64ab656ba5bece5db219026282` (`v1.3.1`), with its pinned dependencies in `tools/fetch_deps.sh` and static MinGW `zlib` `51b7f2abdade71cd9bb0e7a373ef2610ec6f9daf` (`v1.3.1`) |
| [librashader](https://github.com/SnowflakePowered/librashader) `0.12.0` (Ronny Chan) | Runtime shader-preset library loaded beside `xbased` (`librashader.so` on Linux, `librashader.dll` on Windows) | MPL-2.0 / GPL-3.0 (listed in `licenses/xbased-libraries/`) | Linux package: built from source (`tools/fetch_deps.sh`); Windows package: official `librashader-x86_64-windows-v0.12.0-optimized.zip` | commit `87e8a97b50516d997defeaa168173dcd185d4022` (`librashader-v0.12.0`); Windows zip sha256 `521fe0f364bfa705883f9e99fb1733a3a24f0f403bcc5591b6b78f6cff289183` |
| [GE-Proton](https://github.com/GloriousEggroll/proton-ge-custom) 11-19 | The Wine windowsarcadeloader runs the Windows games with (the runner it is tested on) | BSD-3-Clause / LGPL (Wine) and others, see its `LICENSE` | inside the Linux package (downloaded at build time, checked by SHA-256) | `GE-Proton11-19-x86_64.tar.gz` sha256 `84f8a906b3bf0597489050ddc709f205ba13668debeb412e26c921675b877f9f` |
| Microsoft DirectX XACT / XAudio2 runtime | Installed into the launcher's Wine prefix by winetricks (`xact`): SEGA Racing Classic's sound thread crashes on Wine's own XAudio2 | Microsoft DirectX End-User Runtime redistributable (its EULA allows redistribution with an application) | `directx_Jun2010_redist.exe` inside the Linux package (`components/directx/directx9/`), handed to winetricks through `W_CACHE`, so the first start needs no download | winetricks' own mirror and digest: sha256 `8746ee1a84a083a90e37899d71d50d5c7c015e69688a466aa80447f011780c0d` (Microsoft's current download is re-signed, and winetricks refuses it) |
| [winetricks](https://github.com/Winetricks/winetricks) | Installs the XACT runtime into the Wine prefix (windowsarcadeloader runs it) | LGPL-2.1 | inside the Linux package | tag `20260125`, sha256 `431f82fc74000e6c864409f1d8fb495d696c03928808e3e8acffc45179312a7b` |
| [cabextract](https://www.cabextract.org.uk/) 1.11 (Stuart Caie) | Unpacks `directx_Jun2010_redist.exe` for `winetricks xact` on SteamOS / Linux systems that do not preinstall `cabextract` (#5) | GPL-3.0 (`licenses/cabextract-LICENSE.txt`) | built from source into `components/bin/cabextract` inside the Linux package | `cabextract-1.11.tar.gz` sha256 `b5546db1155e4c718ff3d4b278573604f30dd64c3c5bfd4657cd089b823a3ac6` |
| [SDL 3.4.22](https://github.com/libsdl-org/SDL) | The launcher's pads, wheels and force feedback (including Nintendo Switch 2 Pro Controller support) | Zlib | built from pure C source via `sdl3-sys` (`sdl3-src 3.4.22`) and statically linked into the launcher on Linux and Windows | `sdl3-sys 0.7.4+SDL-3.4.22` |
| [libusb](https://github.com/libusb/libusb) 1.0.30 | Dynamically loaded at runtime by SDL3 (`LoadLibrary` / `dlopen`) for USB HID controllers such as the Nintendo Switch 2 Pro Controller | LGPL-2.1-or-later (`licenses/libusb-COPYING.txt` in the Windows package) | Windows: `libusb-1.0.dll` built from pinned release tarball into the package root; Linux: the player's system `libusb-1.0.so.0` when installed | `sdk/packaging/sdl3.pins` (`libusb-1.0.30.tar.bz2`) |
| gamescope, bubblewrap | Full-screen display, scaling (FSR/NIS); the library bound read-only around every game | BSD-2-Clause, LGPL-2.0 | the player's system | — |

## Code we wrote on top of others

| What | Where | Licence |
|---|---|---|
| `--input-pipe` for windowsarcadeloader's launcher (the hub feeds the virtual stick and receives force feedback) | `patches/wal/0001-launcher-input-pipe.patch` | GPL-3.0 (as upstream) |
| windowsarcadeloader's Windows host build (`crates/winhost`: its run on Windows itself, the cabinet's drives with `DefineDosDevice`, junctions instead of symlinks) | `patches/wal/0003-windows-host.patch` | GPL-3.0 (as upstream) |
| Each game's cabinet layout for the input pipe (SEGA Rally 3's sequential shift and handbrake; Sega Chihiro's driving + D-pad menu navigation; SEGA Racing Classic's H lever and four view buttons from a sequential shift) | `crates/sega-core/src/input.rs` | GPL-3.0-or-later |
| `--input-pipe`, Linux case-insensitive `boot.id` XBE resolution, Chihiro DIMM RAM disc speed, `XBASED_DATA_DIR`, and offline network guard for `xbased` | `patches/xbased/0001-rea-launcher-chihiro-and-input-pipe.patch` | GPL-3.0-or-later (as upstream) |

## Images and fonts

| What | Author | Licence | Source |
|---|---|---|---|
| The hub's scenes, `assets/art/*.jpg` (a coast at sunset and at midday, a city avenue, a jungle dirt stage, a speedway by day and by night) | drawn for this launcher from shapes by `scripts/art/scenes.py`; no photos, game files or official art | GPL-3.0-or-later | this repository |
| README screenshots, `docs/images/launcher-*.jpg` | the launcher's own window, taken headless | GPL-3.0-or-later | this repository |
| The launcher's icon, `packaging/appimage/sega-launcher.png` | the rea-launcher-sdk template | MIT OR Apache-2.0 | rea-launcher-sdk |
| Barlow and Barlow Condensed, embedded in the program by rea-launcher-ui | Jeremy Tribby | SIL Open Font License 1.1 (`assets/fonts/OFL.txt`, shipped as `licenses/Barlow-OFL.txt`) | <https://github.com/jpt/barlow> |

## Code we follow

| Project | What we used | Licence |
|---|---|---|
| TeknoParrotUI (teknogods; GPL-era source and a locally decompiled build) | Each cabinet's controls and how TeknoParrot starts each game (read to learn; nothing copied) | GPL-3.0 |

## Thanks

aderumier (windowsarcadeloader), crazyriddler (xbased), the Lindbergh
Development Team (lindbergh-loader), flyinghead (Flycast), GloriousEggroll
(GE-Proton), Stuart Caie (cabextract), Boomslangnz (FFBArcadePlugin, for
showing how these cabinets' force feedback works) and teknogods.
