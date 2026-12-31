# Building

The port is built on a Mac (Apple silicon) and cross-compiled for the Brick
(`aarch64-unknown-linux-gnu`, glibc 2.34, Cortex-A53). Zig is used as the linker. Everything is
built under `build/`, which git ignores: the upstream checkout, the build trees, your firmware,
profiles and logs.

## What the repository holds

| In git | What it is |
|---|---|
| `engine/core-vs-upstream-80943d6.patch` | Turns upstream fm1-emu `80943d6` into the port's core |
| `engine/fm1-eng/` | The engine: its crates, tools, and `engine-api.patch` for its own upstream copy |
| `engine/port/` | The port's files: `main.rs`, `Cargo.toml`, `eng-Cargo.toml`, `build.sh`, `zig-link`, `zig-link-gen`, `Cargo.lock`, `font/` |
| `port/FM-1.sh` | The launcher |
| `port/art/`, `port/gameinfo.xml` | Ports-list artwork and its entry |
| `tools/package-release.sh` | Makes the release zip |

Not in git: firmware of any kind, PGO profiles (they are trained on firmware runs), and the build
trees. `engine/port/Cargo.lock` is the lock file the release was built with. `build.sh` builds
with `--locked --offline`, so run one online build (or `cargo fetch`) first to fill Cargo's cache.

## Tools

- Rust stable through rustup, with the target added:
  `rustup target add --toolchain stable aarch64-unknown-linux-gnu`
- Zig (used as `zig cc -target aarch64-linux-gnu.2.34`)
- LLVM from Homebrew, for `llvm-profdata` (PGO, optional) and `llvm-mc` (`tools/asmcheck.sh`)
- Homebrew SDL2, for the Mac build of the port only

## Setting up the build tree

The layout under `build/`:

```
build/
  upstream/    git clone of https://github.com/joakimeriksson/fm1-emu at 80943d6
  core/        the port's core: upstream 80943d6 + engine/core-vs-upstream-80943d6.patch
  eng/         the engine: engine/fm1-eng/ (+ vendor/ made by tools/vendor.sh)
  port/        the port build tree (engine/port/ files, src/main.rs, core -> ../core)
  sdl-arm64/   Debian's arm64 libSDL2, for link metadata only
```

From the repository root:

```sh
mkdir -p build && cd build

# upstream, pinned
git clone https://github.com/joakimeriksson/fm1-emu.git upstream
git -C upstream checkout --detach 80943d6

# the port's core
mkdir core
git -C upstream archive 80943d6 | tar -x -C core
(cd core && patch -p2 < ../../engine/core-vs-upstream-80943d6.patch)

# the engine (its own workspace vendors upstream's three crates + engine-api.patch)
cp -R ../engine/fm1-eng eng
(cd eng && tools/vendor.sh ../upstream 59842ca)

# the port tree
mkdir -p port/src port/eng
cp ../engine/port/Cargo.toml ../engine/port/Cargo.lock ../engine/port/build.sh ../engine/port/zig-link ../engine/port/zig-link-gen port/
cp ../engine/port/eng-Cargo.toml port/eng/Cargo.toml
cp ../engine/port/main.rs ../engine/port/smooth.rs port/src/
cp -R ../engine/port/font port/src/font
ln -s ../core port/core

# SDL link metadata (KNULLI provides SDL2 at runtime)
mkdir -p sdl-arm64 && (cd sdl-arm64 &&
  curl -fLsS https://deb.debian.org/debian/pool/main/libs/libsdl2/libsdl2-2.0-0_2.26.5+dfsg-1_arm64.deb -o sdl.deb &&
  ar p sdl.deb data.tar.xz | tar xJf -)
ln -sfn libSDL2-2.0.so.0 sdl-arm64/usr/lib/aarch64-linux-gnu/libSDL2.so
```

The core patch is checked against a clean `80943d6`: it applies without errors. The engine's own
workspace stays on `59842ca`, the upstream revision it is checked against; it gives the same
lockstep results against `80943d6`.

`port/eng/Cargo.toml` points at `../../eng/crates/fm1-eng/src/lib.rs` with the `h1core` feature
on, so the port builds the engine against the port's core, not against the engine's vendored
upstream copy.

**Crates the port uses** (`engine/port/Cargo.toml`, versions pinned in `Cargo.lock`): `sdl2`,
`sha2`, `font8x8`, `png` 0.18 and `zune-jpeg` 0.5 (default features off, `std` and `neon`) for
the hub's card pictures. All are pure Rust except `sdl2`, and cross-build for the Brick with the
`zig-link` linker. The fonts are not a crate: `font/fonts.atlas` is made once on the Mac by
`font/atlasgen.rs` (`ab_glyph`) from Barlow and Press Start 2P, both SIL OFL 1.1
(`font/OFL-Barlow.txt`, `font/OFL-PressStart2P.txt`), and included in the binary.

## Building the port for the Brick

```sh
build/port/build.sh "" "$PWD/build/port/target"
```

`build.sh [extra RUSTFLAGS] [target dir]` builds `fm1-brick` with `-Ctarget-cpu=cortex-a53`,
using `zig-link` as the linker and linking against `../sdl-arm64`. The binary is
`<target dir>/aarch64-unknown-linux-gnu/release/fm1-brick`. `zig-link` drops
`-Wl,--fix-cortex-a53-843419`, which Zig does not accept. `zig-link-gen` also rewrites `-u sym` as
`-Wl,-u,sym` for the instrumented build below.

### Optional: a PGO build

Profile-guided optimisation gives a further 5–24 % per firmware. The profile has to be trained on
your own firmware, so it is never shipped:

```sh
# 1. instrumented build
ZL=zig-link-gen build/port/build.sh "-Cprofile-generate=/userdata/roms/ports/fm1/pgo" "$PWD/build/port/target-gen"
# 2. copy it to the Brick, play each firmware you use for a few minutes, quit; fetch the .profraw files
# 3. merge them and build with the profile
llvm-profdata merge -o build/port/port.profdata <profraw dir>/*.profraw
build/port/build.sh "-Cprofile-use=$PWD/build/port/port.profdata" "$PWD/build/port/target-pgo"
```

Train on the same kind of load you play: notes held and sequences running, not an idle screen.

## Engine binaries and tests on the Mac

In `build/eng` (against its vendored upstream `59842ca`, the reference):

```sh
cargo build --release --offline
cargo test --release --offline -p fm1-eng    # encoder, context offsets, short lockstep of 3 firmwares
tools/asmcheck.sh                            # encoder vs llvm-mc
tools/l1-corpus.sh 3000                      # lockstep, 3 guest s per corpus firmware
```

`tools/brick-build.sh [workspace] [target dir]` cross-builds the engine's binaries (`lockstep`,
`bench`) for the Brick.

`--offline` needs the crates already in Cargo's cache. Drop it the first time.

The corpus (`build/corpus/*.fwsc`) is your own firmware. `tools/l1-corpus.sh` runs every `.fwsc` in it.

## The port on the Mac

The port also builds and runs on macOS with Homebrew's SDL2, without the Brick. This is how the
picker, preboot and controls logic are tested, with SDL's dummy drivers:

```sh
cd build/port && LIBRARY_PATH=/opt/homebrew/lib cargo build --release --target-dir target-mac
SDL_VIDEODRIVER=dummy SDL_AUDIODRIVER=dummy target-mac/release/fm1-brick <data dir>
```

`<data dir>` holds `firmware/` and `saves/`, as `fm1/` does on the device.

## Packaging a release

`tools/package-release.sh <fm1-brick binary> <version>` makes the release zip in `build/release/`,
laid out as KNULLI's `roms/` share:

```
ports/FM-1.sh
ports/fm1/fm1-brick
ports/fm1/gameinfo.xml, cover.png, marquee.png   (ports-list entry and artwork)
ports/fm1/firmware/README.txt      (put .fwsc packages here)
ports/fm1/LICENSE.txt              (this repository's MIT licence)
ports/fm1/LICENSE-fm1-emu.txt      (fm1-emu's MIT licence, required with the binary)
ports/fm1/OFL-Barlow.txt, OFL-PressStart2P.txt
```

It also writes `SHA256SUMS`. Release binaries are PGO builds; their profile is trained on firmware
runs, so it is not in the repository.
