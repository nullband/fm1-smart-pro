# Changelog

All notable changes to FM-1 for the TrimUI Brick. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow
[Semantic Versioning](https://semver.org/).

Releases before 1.1.1 were made while the project was developed in a private repository. Their
entries are kept here as history; 1.1.1 is the first release from this repository.

## Smart Pro version, 1.1.1-2 - 2026-12-31

Changes in this fork only, on top of 1.1.1.

### Added
- `copex`, the chip's CORDIC instruction. SHRUB 2.90's presets use it and stopped the emulator without
  it. This is [fm1-emu pull request 319](https://github.com/joakimeriksson/fm1-emu/pull/319) by
  amorgan101010 (MIT), not merged upstream yet.

### Changed (speed)
- `sat16` and the 64-bit pair divide are translated in line instead of leaving translated code.
- Writes to the GPIO configuration registers are done in place.
- The LCD's DMA data is taken a row at a time.
- Core 1's wait loops are skipped more often (`fm1-soc/src/spin.rs`).
- `FM-1.sh` sets `FM1_SLICE=2048` (1024 in the binary): fewer hand-overs between the two cores.
- The PGO profile was trained again, with four of SHRUB 2.90's heaviest presets and five other firmwares.

### Tested
- On one Smart Pro: heavy SHRUB 2.90 presets ran at 0.83-0.93x before; a short session after ran at 1.00x
  (0.94x in the first 5 s, while it loaded), no crackle heard. The binary there differed only in a lower default clock for two other firmwares.
- On a Mac: SHRUB 2.90, Crescent 2.2.0, Niagara Drift 0.5, MONODRONE 1.5, FRASIL 3.5 and Radio To Drone
  1.2.2 run with 0 missed refills, and are SAME in lockstep (SHRUB with `FM1_HLE_C1SPIN=0`). Six SHRUB
  presets were rendered through this engine and `FM1_ENGINE=upstream`: same level and stereo width.

### Known issues
- Other firmwares were not tried with these changes.
- Crescent and Niagara Drift can need `FM1_MHZ=180` on the Smart Pro.

## [1.1.1] - 2026-12-30

### Changed
- The first public source release. The code is 1.1.0's without the old emulation path's
  per-firmware shortcuts, which only took effect with `FM1_ENGINE=upstream`. The engine, the
  default for every firmware, never used them.
- A firmware booting behind the picker counts as ready from 7 s of guest time for every firmware
  (`FM1_PREBOOT_MIN_MS`; it was 5 s for most).
- The release binary is built with profile-guided optimisation, like 1.1.0's. The profile is
  trained on firmware runs and is not published; `docs/building.md` shows how to make your own.
- `engine/port/build.sh` rewrites Cargo's registry path in the binary (`/cargo/registry/src`), so
  no build machine's home folder ends up in it.

### Tested
- On the Mac, from a clean checkout by the steps in `docs/building.md`: the core patch applies
  to upstream `80943d6`, the port builds with `--locked`, the engine is SAME in lockstep against
  upstream on all eleven corpus firmwares (3 guest s each), and its tests pass.
- Against 1.1.0's source, the port's engine gives the same lockstep logs and the same instruction
  counts on both cores.
- On a Brick Pro, the release binary (PGO-built) against 1.1.0's, five firmwares in turn with
  played notes: FM-1+VA v102 and SHRUB 2026-12-12 at 1.00x with both; SHRUB v1.92 1.04-1.06x
  (1.1.0: 1.01x), SHRUB V2.68 1.00-1.10x (1.05x), SHRUB 2026-12-13 0.88-0.91x (0.88x).

### Known issues
- SHRUB 2026-12-13 runs below real time (about 0.9x), as in 1.1.0.
- The others are as in 1.1.0 below.

## 1.1.0 - 2026-12-30

### Added
- Artwork for the ports list: a cover (`port/art/cover.png`, image and thumbnail) and a marquee
  (the logo alone), made in Blender by `port/art/cover.py`, with a `gameinfo.xml` entry and a
  description. The release zip carries them in `ports/fm1/`.

### Changed
- The port's core is merged with upstream fm1-emu master (`80943d6`, 72 commits since `59842ca`):
  upstream's new instruction coverage (MAC forms, packed arithmetic, carry rotates, binary16,
  the table executors), interpreter fixes and the rep-loop exit rule. The core's old JIT
  (`jit.rs`, used only with `FM1_ENGINE=upstream` or `FM1_ENG_CORE1=0`) stays the port's own; upstream's
  rewrite of it is not taken. The patch is now `engine/core-vs-upstream-80943d6.patch`.
- The button printed SEL on the FM-1 is now called SEL on the play screen and in the docs (it
  was SCL, Felucca's name for it, as upstream renamed it). Control files that say `SCL` still
  work.
- In NAVIGATE (the slider down), a tap on R2 now hands the buttons to KEYS, as in PLAY. Before,
  the strip showed KEYS but the buttons still navigated.

### Tested
- On the Mac: the engine in lockstep against upstream `80943d6`, SAME on all eleven corpus
  firmwares (3 guest s each); the engine's tests pass; speed is unchanged (within 1%).
- On the Brick: SHRUB and Baud Girl v102 at 1.00x real time with 0 missed refills (emulation
  67-75% busy), both the release build and the PGO build; NAVIGATE + R2 plays KEYS.

### Known issues
- The core's old JIT fails upstream's new test
  `a_compiled_branch_to_a_rep_loops_end_leaves_the_loop` (a branch from inside a rep loop to
  the loop's own end): its compiled rep loops (`FM1_JIT_REP`) and another path leave the loop
  running. Upstream `59842ca`, which the earlier core was built on, had this bug too (upstream's
  commit `06f7dd0` fixed it for upstream's own JIT). The port runs both cores on the new engine,
  which is not affected; the old JIT runs only with `FM1_ENGINE=upstream` or `FM1_ENG_CORE1=0`. Upstream's
  `a_rep_loop_compiled_whole_matches_the_interpreter` also fails, but only on its check of how
  much runs as whole compiled loops, a feature of upstream's JIT that the port's doesn't have.

## 1.0.0 - 2026-12-30

The first release. It bundles everything built since the first benchmark in December 2026; the
newest work is listed first.

### Added

**The play screen as the FM-1's panel**
- The FM-1's screen in the middle and its 14 buttons as tiles on both sides, in the synth's own
  order. Each tile shows the Brick buttons that press it, and a dot that lights as the firmware
  lights that button's LED.
- A bottom strip with the eight knobs (SELECT, PRESETS, ALGORITHM, KNOB1-4, MASTER): left/right
  choose, up/down turn, and the pointer moves as you turn. PRESETS is chosen at the start.
- **KEYS:** tap R2 to switch the strip to eight notes of a scale, played with the D-pad and the
  face buttons. Eight scales: MAJOR, MINOR, DORIAN, MIXOLYDIAN, PENTATONIC, MINOR PENT, BLUES,
  CHROMATIC. L2 + R2 changes the root and the scale.
- **Zoom:** R2 + SELECT, or View in the port menu, shows the FM-1's screen alone at 768 px.

**Port menu**
- **Latency:** Balanced (as before), Stable (twice the buffer, for firmwares that click) or Fast
  (about 25 ms less delay).
- **Sound:** the Brick's output, a USB DAC or headphones, or both at once.
- Both settings are kept in `fm1/ui.ini`. `FM1_AUDIO_SAMPLES`, `FM1_AUDIO_OUT` and
  `FM1_AUDIO_DEVICE` override them.

**USB**
- The Brick as a USB MIDI instrument: "FM-1 Brick" on a computer, played from a DAW.
- USB audio to the computer, so a DAW can record the Brick's sound over the same cable.
- USB MIDI keyboards plugged into the Brick play the firmware.

**Firmware picker**
- **LOCAL:** firmware packages from `fm1/firmware/`, each with its own screen as you last left it.
- **HUB:** every FM-1 firmware on The Firmware Hub, downloaded from its maker's GitHub release,
  checked against the list's SHA-256 and installed into LOCAL. Updates and withdrawn versions are
  marked.
- The picker is styled after the hub (its colours, cards with the makers' pictures).
- Preboot: the firmwares used last boot behind the picker.
- Preset carry-over to a new version of the same firmware.

**Controls**
- Layers on the shoulders: L2 FUNCTION, R2 knobs, L2 + R2 keyboard. A help map appears when one
  is held.
- Function buttons stay down while held; R2 latches them, and a tap on L2 lets every latch go.
- Brick Pro: sticks turn the knobs, F1 goes back to the picker, F2 latches, and the slider picks
  PLAY or NAVIGATE.
- Per-firmware button layouts, with an on-device editor.
- The F1/F2 LEDs show REC.

**Engine**
- `fm1-eng`, a translating engine for FM-1 code on ARM64, with core 1 on its own thread and I/O
  handled in translated code. Ten of the eleven firmwares tested run at full speed at 240 MHz,
  with no per-firmware tricks.
- `FM1_RENDER=<folder>` draws the UI's pictures for the documentation, without a firmware.

### Changed
- Only the parts of the screen that changed are drawn and uploaded. A note or a knob click costs
  4–6 ms on the Brick instead of a 14 ms full redraw.
- The documentation was reorganised.

### Known issues
- Melodee 1.6.1 runs at 0.87× real time.
- X0X 1.3.1 keeps up at 97–98 % CPU, so a heavy pattern may still fall behind.
- Only eleven firmwares have been tested. Hub firmwares that were never run here are marked
  "untested here"; one that draws nothing and plays nothing for 20 s is stopped and marked
  "does not run".
- With the slider in NAVIGATE, a tap on R2 shows the KEYS strip, but the face buttons still
  navigate.
- The release binary is built without profile-guided optimisation, because the profiles are
  trained on firmware runs and are not published. The speeds in the README come from a PGO build,
  so the release may need a little more CPU. This binary was built from the same source as the
  PGO build that was tested on a Brick Pro on 2026-12-30 (SHRUB V2.68 at 1.00x, 0 missed), but it
  has not itself been run on a device yet.
- Upstream fm1-emu has 72 commits since the core this release is built on (`59842ca`); they are
  not merged yet.

[1.1.1]: ../../releases/tag/v1.1.1
