#!/bin/sh
# Builds the launcher's components from pinned sources into a components folder:
#   lindbergh/  lindbergh-loader (CC BY-NC-SA 4.0, shipped in the Linux package by owner
#               decision 2026-11-16) with any patches/lindbergh applied, in a throwaway
#               ubuntu:22.04 container (docker or podman)
#   wal/        windowsarcadeloader (GPL-3.0) with patches/wal applied: arcade-launcher (Linux),
#               arcade-launcher.exe (its Windows build), and only the payloads and systemprofiles
#               this hub's games load (europar, ringedge, segashell; all 32-bit, so the 32-bit
#               wal-loader), every Windows target linked with LLD (needs Rust with the
#               i686/x86_64-pc-windows-gnu targets, MinGW and LLD); not rebuilt while its commit,
#               its patches and this list are unchanged
#   runner/     GE-Proton 11-17
# (every download: packaging/components.pins, fetched and checked by sdk/packaging/pins.sh)
#   winetricks  pinned, checked by SHA-256 (windowsarcadeloader installs native XAudio with it)
#   bin/        cabextract 1.11 (GPL-3.0), so winetricks' xact verb works on SteamOS / Linux
#               without a host cabextract package (#5)
#   directx/    Microsoft's DirectX June 2010 redistributable, checked by SHA-256: winetricks'
#               xact verb reads it from here (W_CACHE), so the first start needs no download
#   flycast/    Flycast 2.7 (GPL-2.0), its official Linux AppImage unpacked (usr/: the program
#               and the libraries it carries), checked by SHA-256, with its licence (F355)
#   flycast-win/ Flycast 2.7's official Windows build (one flycast.exe), checked by SHA-256,
#               with its licence: the Windows package's components/flycast
#   xbased/     xbased (GPL-3.0-or-later) built from source with patches/xbased applied (Linux x86-64)
#   xbased-win/ xbased cross-compiled for Windows x64 with Clang + LLD and librashader.dll
#   art/        the window's original illustrations (the Barlow typefaces are in the program)
# usage: scripts/build-components.sh <components dir> [lindbergh|wal|runner|winetricks|cabextract|directx|flycast|flycast-win|xbased|xbased-win|assets ...]
# LAUNCHER_FEATURES: passed to windowsarcadeloader's build (packages: sdl3/build-from-source-static)
set -eu
here=$(cd "$(dirname "$0")/.." && pwd)
out=$(mkdir -p "$1" && cd "$1" && pwd); shift
parts=${*:-lindbergh wal runner winetricks cabextract directx flycast flycast-win xbased xbased-win assets}
work="$out/.build"; mkdir -p "$work"

LINDBERGH_REPO=https://github.com/lindbergh-loader/lindbergh-loader
LINDBERGH_COMMIT=0af606d845b70339c335785c0eba68b47b78df3c
WAL_REPO=https://github.com/aderumier/windowsarcadeloader
WAL_COMMIT=4f42c6d86ddaaa9d2e4e8c21e0046bb3027b111d
XBASED_REPO=https://github.com/crazyriddler/xbased
XBASED_COMMIT=726d76e026f5cb64ab656ba5bece5db219026282
ZLIB_REPO=https://github.com/madler/zlib
ZLIB_COMMIT=51b7f2abdade71cd9bb0e7a373ef2610ec6f9daf
RUNNER=GE-Proton11-17-x86_64
# the downloads, checked by SHA-256 (packaging/components.pins)
. "$here/sdk/packaging/pins.sh"
fetch() { # pin dir: the file's path
  mkdir -p "$2"
  PIN_FILE="$here/packaging/components.pins" PIN_DIR='' pin_fetch "$1" "$2"
}

checkout() { # repo commit dir
  [ -d "$3/.git" ] || git clone -q "$1" "$3"
  git -C "$3" fetch -q origin "$2" 2>/dev/null || true
  git -C "$3" checkout -q --force "$2"
  git -C "$3" clean -qfdx
}

prepare_xbased() {
  checkout "$XBASED_REPO" "$XBASED_COMMIT" "$work/xbased"
  for p in "$here"/patches/xbased/*.patch; do [ -f "$p" ] && git -C "$work/xbased" apply "$p"; done
  bash "$work/xbased/tools/fetch_deps.sh" "$work/xbased-deps"
}

for part in $parts; do case $part in
lindbergh)
  stamp="$LINDBERGH_COMMIT $(cat "$here"/scripts/lindbergh-in-container.sh "$here"/patches/lindbergh/*.patch 2>/dev/null | sha256sum | cut -c1-16)"
  if [ -f "$out/lindbergh/.stamp" ] && [ "$(cat "$out/lindbergh/.stamp")" = "$stamp" ]; then
    echo "lindbergh: up to date ($stamp)"
    continue
  fi
  checkout "$LINDBERGH_REPO" "$LINDBERGH_COMMIT" "$work/lindbergh-loader"
  for p in "$here"/patches/lindbergh/*.patch; do [ -f "$p" ] && git -C "$work/lindbergh-loader" apply "$p"; done
  engine=$(command -v docker || command -v podman) || { echo "lindbergh: needs docker or podman" >&2; exit 1; }
  rm -rf "$out/lindbergh"; mkdir -p "$out/lindbergh"
  "$engine" run --rm -v "$work/lindbergh-loader:/src:ro" -v "$out/lindbergh:/out" \
    -v "$here/scripts/lindbergh-in-container.sh:/build.sh:ro" -e OWNER="$(id -u):$(id -g)" \
    ubuntu:22.04 sh /build.sh
  cp "$work/lindbergh-loader/libs/libssl.so.0.9.7" "$work/lindbergh-loader/libs/libcrypto.so.0.9.7" \
     "$work/lindbergh-loader/libs/libopenal.so.0" "$out/lindbergh/"
  cp "$work/lindbergh-loader/LICENSE.md" "$out/lindbergh/LICENSE.md"
  f=$(fetch openssl-license "$work/openssl")
  cp "$f" "$out/lindbergh/notices/OpenSSL-0.9.7-LICENSE.txt"
  echo "$stamp" > "$out/lindbergh/.stamp"
  ;;
wal)
  stamp="$WAL_COMMIT sega-only $(cat "$here"/patches/wal/*.patch | sha256sum | cut -c1-16)"
  if [ -f "$out/wal/.stamp" ] && [ "$(cat "$out/wal/.stamp")" = "$stamp" ]; then
    echo "wal: up to date ($stamp)"
    continue
  fi
  checkout "$WAL_REPO" "$WAL_COMMIT" "$work/windowsarcadeloader"
  for p in "$here"/patches/wal/*.patch; do git -C "$work/windowsarcadeloader" apply "$p"; done
  # Only what SEGA Rally 3 (europar: wal_europar.dll as the game's xinput1_3.dll, and
  # wal-loader for its GameShell), SEGA Racing Classic (ringedge: wal_ringedge.dll through
  # wal-loader; its WAL_TYPEX_JVS_* board is payload-common's jvs_board, inside that DLL) and
  # Daytona (segashell: wal_segashell.dll through wal-loader) load. The other arcades' payloads
  # were fresh unsigned injection binaries Defender's cloud heuristics flagged
  # (Trojan:Win32/Suschil!rfn, #12). Every Windows target links with LLD (GNU ld 2.47
  # mis-links Rust's Windows import tables).
  (cd "$work/windowsarcadeloader" && \
    export PATH="$HOME/.cargo/bin:$PATH" \
      CARGO_TARGET_I686_PC_WINDOWS_GNU_RUSTFLAGS="-C link-arg=-fuse-ld=lld" \
      CARGO_TARGET_X86_64_PC_WINDOWS_GNU_RUSTFLAGS="-C link-arg=-fuse-ld=lld" && \
    cargo build --release -p wal-launcher ${LAUNCHER_FEATURES:+--features "$LAUNCHER_FEATURES"} && \
    cargo build --release --target x86_64-pc-windows-gnu -p wal-winhost && \
    cargo build --release --target i686-pc-windows-gnu \
      -p wal-payload-europar -p wal-payload-ringedge -p wal-payload-segashell && \
    cargo build --release --target i686-pc-windows-gnu -p wal-loader --bin wal-loader)
  rm -rf "$out/wal/payloads" "$out/wal/systemprofiles"
  mkdir -p "$out/wal/payloads" "$out/wal/systemprofiles"
  cp "$work/windowsarcadeloader/target/release/arcade-launcher" "$out/wal/"
  cp "$work/windowsarcadeloader/target/x86_64-pc-windows-gnu/release/arcade-launcher.exe" "$out/wal/"
  for f in wal_europar.dll wal_ringedge.dll wal_segashell.dll wal-loader.exe; do
    cp "$work/windowsarcadeloader/target/i686-pc-windows-gnu/release/$f" "$out/wal/payloads/$f"
  done
  for sys in europar ringedge segashell; do
    cp -r "$work/windowsarcadeloader/systemprofiles/$sys" "$out/wal/systemprofiles/$sys"
  done
  cp "$work/windowsarcadeloader/LICENSE" "$out/wal/LICENSE"
  echo "$stamp" > "$out/wal/.stamp"
  ;;
runner)
  f=$(fetch runner "$work")
  tar -xzf "$f" -C "$work"
  rm -rf "$out/runner"; mv "$work/$RUNNER/files" "$out/runner"
  ;;
winetricks)
  f=$(fetch winetricks "$work")
  install -m 755 "$f" "$out/winetricks"
  ;;
cabextract)
  if [ ! -x "$out/bin/cabextract" ]; then
    f=$(fetch cabextract "$work")
    rm -rf "$work/cabextract-1.11"
    tar -xzf "$f" -C "$work"
    (cd "$work/cabextract-1.11" && ./configure --quiet && make -s -j"$(nproc 2>/dev/null || echo 2)")
    mkdir -p "$out/bin"
    install -m 755 "$work/cabextract-1.11/cabextract" "$out/bin/cabextract"
    cp "$work/cabextract-1.11/COPYING" "$out/bin/cabextract-LICENSE.txt"
  fi
  ;;
directx)
  f=$(fetch directx "$work")
  # winetricks' cache layout: <W_CACHE>/directx9/<file>
  mkdir -p "$out/directx/directx9"; cp "$f" "$out/directx/directx9/"
  ;;
flycast)
  f=$(fetch flycast "$work")
  # the AppImage unpacks itself (no FUSE needed); its program finds the libraries beside it
  # (RUNPATH $ORIGIN/../lib)
  rm -rf "$work/squashfs-root"; chmod +x "$f"
  (cd "$work" && "$f" --appimage-extract >/dev/null)
  rm -rf "$out/flycast"; mkdir -p "$out/flycast"
  mv "$work/squashfs-root/usr" "$out/flycast/usr"; rm -rf "$work/squashfs-root"
  l=$(fetch flycast-license "$work/flycast-license")
  cp "$l" "$out/flycast/LICENSE"
  ;;
flycast-win)
  f=$(fetch flycast-win "$work")
  rm -rf "$out/flycast-win"; mkdir -p "$out/flycast-win"
  unzip -q "$f" flycast.exe -d "$out/flycast-win"
  l=$(fetch flycast-license "$work/flycast-license")
  cp "$l" "$out/flycast-win/LICENSE"
  ;;
xbased)
  stamp="$XBASED_COMMIT notices $(cat "$here"/patches/xbased/*.patch | sha256sum | cut -c1-16)"
  if [ -f "$out/xbased/.stamp" ] && [ "$(cat "$out/xbased/.stamp")" = "$stamp" ]; then
    echo "xbased: up to date ($stamp)"
    continue
  fi
  prepare_xbased
  rm -rf "$work/xbased-build-linux"
  cmake -S "$work/xbased/native" -B "$work/xbased-build-linux" -G Ninja \
    -DCMAKE_BUILD_TYPE=Release \
    -DXBASED_LTO=OFF \
    -DNC_DEPS="$work/xbased-deps" \
    -DCMAKE_C_COMPILER=clang \
    -DCMAKE_CXX_COMPILER=clang++ \
    -DCMAKE_C_FLAGS="-DXBASED_NO_NETWORK=1" \
    -DCMAKE_CXX_FLAGS="-DXBASED_NO_NETWORK=1"
  cmake --build "$work/xbased-build-linux" --parallel
  strip --strip-unneeded "$work/xbased-build-linux/xbased"
  rm -rf "$out/xbased"; mkdir -p "$out/xbased"
  install -m 755 "$work/xbased-build-linux/xbased" "$out/xbased/xbased"
  cp "$work/xbased-build-linux/librashader.so" "$out/xbased/librashader.so"
  cp -r "$work/xbased-build-linux/shaders" "$work/xbased-build-linux/mods" \
        "$work/xbased-build-linux/cheats" "$work/xbased-build-linux/fonts" "$out/xbased/"
  cp "$work/xbased/COPYING" "$out/xbased/COPYING"
  cp -r "$work/xbased/licenses" "$out/xbased/licenses"
  # which of its files are under which licence (shaders, APU, FSR...)
  cp "$work/xbased/LICENSE" "$out/xbased/licenses/xbased-LICENSE-index.txt"
  echo "$stamp" > "$out/xbased/.stamp"
  ;;
xbased-win)
  stamp="$XBASED_COMMIT $ZLIB_COMMIT notices $(cat "$here"/patches/xbased/*.patch | sha256sum | cut -c1-16)"
  if [ -f "$out/xbased-win/.stamp" ] && [ "$(cat "$out/xbased-win/.stamp")" = "$stamp" ]; then
    echo "xbased-win: up to date ($stamp)"
    continue
  fi
  prepare_xbased
  # Debian bookworm's Clang 14 does not auto-detect MinGW GCC directories with
  # -posix/-win32 suffixes (e.g. /usr/lib/gcc/x86_64-w64-mingw32/12-posix), so
  # pass the GCC runtime library and C++ header directories explicitly.
  mingw_gxx=$(command -v x86_64-w64-mingw32-g++-posix || command -v x86_64-w64-mingw32-g++)
  mingw_gcc_dir=$(dirname "$("$mingw_gxx" -print-libgcc-file-name)")
  mingw_ld_flags="-fuse-ld=lld -L$mingw_gcc_dir"
  mingw_cxx_inc=""
  if [ -d "$mingw_gcc_dir/include/c++" ]; then
    mingw_cxx_inc="-isystem $mingw_gcc_dir/include/c++ -isystem $mingw_gcc_dir/include/c++/x86_64-w64-mingw32 -isystem $mingw_gcc_dir/include/c++/backward"
  fi
  sysroot="$work/xbased-win-sysroot"
  if [ ! -f "$sysroot/lib/libz.a" ] || [ ! -f "$sysroot/.stamp-$ZLIB_COMMIT" ]; then
    checkout "$ZLIB_REPO" "$ZLIB_COMMIT" "$work/zlib"
    rm -rf "$work/zlib-build-win" "$sysroot"
    cmake -S "$work/zlib" -B "$work/zlib-build-win" -G Ninja \
      -DCMAKE_SYSTEM_NAME=Windows \
      -DCMAKE_SYSTEM_PROCESSOR=x86_64 \
      -DCMAKE_BUILD_TYPE=Release \
      -DCMAKE_C_COMPILER=clang \
      -DCMAKE_C_COMPILER_TARGET=x86_64-w64-mingw32 \
      -DCMAKE_RC_COMPILER=x86_64-w64-mingw32-windres \
      -DCMAKE_EXE_LINKER_FLAGS="$mingw_ld_flags" \
      -DCMAKE_SHARED_LINKER_FLAGS="$mingw_ld_flags" \
      -DZLIB_BUILD_EXAMPLES=OFF
    cmake --build "$work/zlib-build-win" --target zlibstatic --parallel
    mkdir -p "$sysroot/include" "$sysroot/lib"
    cp "$work/zlib/zlib.h" "$work/zlib-build-win/zconf.h" "$sysroot/include/"
    cp "$work/zlib-build-win/libzlibstatic.a" "$sysroot/lib/libz.a"
    touch "$sysroot/.stamp-$ZLIB_COMMIT"
  fi
  rm -rf "$work/xbased-build-win"
  cmake -S "$work/xbased/native" -B "$work/xbased-build-win" -G Ninja \
    -DCMAKE_SYSTEM_NAME=Windows \
    -DCMAKE_SYSTEM_PROCESSOR=x86_64 \
    -DCMAKE_BUILD_TYPE=Release \
    -DXBASED_LTO=OFF \
    -DNC_DEPS="$work/xbased-deps" \
    -DCMAKE_C_COMPILER=clang \
    -DCMAKE_C_COMPILER_TARGET=x86_64-w64-mingw32 \
    -DCMAKE_CXX_COMPILER=clang++ \
    -DCMAKE_CXX_COMPILER_TARGET=x86_64-w64-mingw32 \
    -DCMAKE_RC_COMPILER=x86_64-w64-mingw32-windres \
    -DCMAKE_C_FLAGS="-I$sysroot/include -DXBASED_NO_NETWORK=1" \
    -DCMAKE_CXX_FLAGS="$mingw_cxx_inc -I$sysroot/include -DXBASED_NO_NETWORK=1" \
    -DCMAKE_EXE_LINKER_FLAGS="$mingw_ld_flags -L$sysroot/lib" \
    -DCMAKE_SHARED_LINKER_FLAGS="$mingw_ld_flags -L$sysroot/lib" \
    -DZLIB_LIBRARY="$sysroot/lib/libz.a" \
    -DZLIB_INCLUDE_DIR="$sysroot/include"
  cmake --build "$work/xbased-build-win" --parallel
  strip_win=$(command -v llvm-strip || command -v x86_64-w64-mingw32-strip || true)
  [ -n "$strip_win" ] && "$strip_win" --strip-unneeded "$work/xbased-build-win/xbased.exe"
  rm -rf "$out/xbased-win"; mkdir -p "$out/xbased-win"
  cp "$work/xbased-build-win/xbased.exe" "$out/xbased-win/xbased.exe"
  f=$(fetch librashader-win "$work/librashader-win")
  unzip -q -j -o "$f" librashader.dll -d "$out/xbased-win"
  cp -r "$work/xbased-build-win/shaders" "$work/xbased-build-win/mods" \
        "$work/xbased-build-win/cheats" "$work/xbased-build-win/fonts" "$out/xbased-win/"
  cp "$work/xbased/COPYING" "$out/xbased-win/COPYING"
  cp -r "$work/xbased/licenses" "$out/xbased-win/licenses"
  # which of its files are under which licence (shaders, APU, FSR...)
  cp "$work/xbased/LICENSE" "$out/xbased-win/licenses/xbased-LICENSE-index.txt"
  echo "$stamp" > "$out/xbased-win/.stamp"
  ;;
assets)
  rm -rf "$out/art" "$out/fonts"; cp -r "$here/assets/art" "$out/art"
  ;;
*) echo "unknown part $part" >&2; exit 2;;
esac; done
echo "components ready in $out"
