# FM-1 for the TrimUI Smart Pro

A fork of [noerdk/fm1-brick](https://github.com/noerdk/fm1-brick) that fits its screen and buttons to the
**TrimUI Smart Pro** (1280 x 720). The port, the engine and everything that makes it run are noerdk's
work, built on [fm1-emu](https://github.com/joakimeriksson/fm1-emu) by Joakim Eriksson.

<table>
<tr>
<td width="50%"><img src="docs/images/smart-pro/play-knobs.png" alt="The play screen with the knobs, 1280 x 720"></td>
<td width="50%"><img src="docs/images/smart-pro/play-keys.png" alt="The play screen with the keys"></td>
</tr>
</table>

<sub>Drawn by the port itself with a made-up synth screen, so no firmware's screen is shown.</sub>

**What is different here**

- The whole 1280 x 720 screen is used: the FM-1's screen at three times its size in the middle, the
  controls on both sides.
- The FM-1's screen is enlarged with smooth edges, and all text uses one clean font.
- In KEYS the notes are drawn where the buttons are on the Smart Pro.
- F1, F2 and stick clicks are gone from the help, as the Smart Pro has none.
- SHRUB 2.90's presets load, and heavy ones that crackled now play at full speed. `copex`, the instruction they need, is
  [amorgan101010's work](https://github.com/joakimeriksson/fm1-emu/pull/319) for fm1-emu.
  The speed changes are in the [changelog](CHANGELOG.md).

No firmware is included and none is changed.

**Install** (Smart Pro running [KNULLI](https://knulli.org))

1. Download `FM-1-SmartPro-v1.1.1-2.zip` from the [latest release](../../releases/latest).
2. Unzip it onto the SD card's `roms/` folder, so that you get `roms/ports/FM-1.sh` and `roms/ports/fm1/`.
3. Put your `.fwsc` packages into `roms/ports/fm1/firmware/`, or use the HUB tab (it needs Wi-Fi).
4. Update the game lists, then open **FM-1** under **Ports**.

If you already use noerdk's version or an earlier one of this, replace `FM-1.sh` and `fm1/fm1-brick` with
the ones from the zip. Your firmware and saves stay as they are.

**Good to know**

- Tried on one Smart Pro. The Smart Pro S is untested.
- The heaviest firmwares can drop sound. noerdk's `FM1_MHZ` setting ([docs/configuration.md](docs/configuration.md))
  can help: `export FM1_MHZ=180` near the top of `FM-1.sh` runs the emulated chip slower, for every firmware.
  It suits Crescent 2.2.0 and Niagara Drift 0.5. Leave it out for SHRUB, whose sound it changes.
- The speed changes were tried with six firmwares, listed in the [changelog](CHANGELOG.md). If another one got
  worse, the [previous version](../../releases/tag/v1.1.1-smartpro) is still there.
- For a Brick or Brick Pro use [the original](https://github.com/noerdk/fm1-brick).
- The enlarging follows AMD's FidelityFX Super Resolution 1 (MIT, [licence](licenses/FidelityFX-FSR-LICENSE)).

Everything below is noerdk's own README, for the Brick. The zip, the pictures and the speed table in it are the original's.

---

<div align="center">

<img src="docs/images/banner.jpg" alt="FM-1 on two Brick Pro-style handhelds, white and black, over a neon synthwave grid">

# FM-1 for the TrimUI Brick

**Run M-VAVE FM-1 synthesizer firmwares in real time on a handheld.**
Load your own firmware from the SD card, or browse and install firmwares from
[The Firmware Hub](https://thefirmwarehub.com) right on the device.

[![Release](https://img.shields.io/badge/release-v1.1.1-42f5f5?style=flat-square)](CHANGELOG.md)
[![Licence: MIT](https://img.shields.io/badge/licence-MIT-5fe3a1?style=flat-square)](LICENSE)
[![Platform](https://img.shields.io/badge/platform-KNULLI%20%C2%B7%20Brick%20%2F%20Brick%20Pro-f2c46d?style=flat-square)](#install)
[![Rust](https://img.shields.io/badge/rust-stable-ff7a59?style=flat-square)](docs/building.md)
[![Firmwares tested](https://img.shields.io/badge/firmwares%20tested-11-a39a94?style=flat-square)](#compatibility)

[Install](#install) · [Features](#features) · [Controls](#controls) · [Compatibility](#compatibility) · [Build](#build-from-source) · [Docs](#documentation) · [Changelog](CHANGELOG.md)

</div>

---

FM-1 for the TrimUI Brick is a KNULLI port that turns the Brick and Brick Pro into an M-VAVE
FM-1. It runs the synth's firmware on its own engine, `fm1-eng`, which translates FM-1 code to
ARM64 on the fly, so ten of the eleven firmwares tested run at full speed, at their real 240 MHz
clock. Around the FM-1's screen it draws the synth's panel: its 14 buttons with their LEDs, its
knobs, and a keyboard you play with the D-pad and face buttons.

> **No firmware is included.** You bring your own `.fwsc` packages, or download them through the
> HUB tab straight from their makers' releases.

## Features

### Local and remote firmware

- **LOCAL:** drop `.fwsc` update packages into `ports/fm1/firmware/` and they appear in the
  picker, each with the picture of its own screen as you last left it.
- **HUB (remote):** the HUB tab lists every FM-1 firmware on
  [The Firmware Hub](https://thefirmwarehub.com), with its maker, version, licence and
  description. Press A and the port downloads the package from the maker's GitHub release,
  checks its size and SHA-256 against the list, and installs it into LOCAL. Updates and withdrawn
  versions are marked. The list is read at most once a day, and nothing about you or the device
  is sent ([docs/hub.md](docs/hub.md)).
- **Preboot:** the firmwares you used last boot behind the picker, so choosing one is instant.
- **Preset carry-over:** move your saved presets to a new version of the same firmware.

### Plays like the hardware

- **Real time:** a translating engine with core 1 on its own thread runs firmwares at their real
  clock, with no per-firmware tricks ([what makes it fast](docs/what-we-built.md)).
- **The panel around the screen:** the FM-1's 14 buttons as tiles, laid out as on the synth, each
  with the Brick buttons that press it and an LED that lights as the firmware lights it.
- **KNOBS and KEYS:** tap R2 to switch the bottom strip between eight knobs (left/right choose,
  up/down turn) and eight notes of a scale (MAJOR, MINOR, DORIAN, MIXOLYDIAN, PENTATONIC,
  MINOR PENT, BLUES, CHROMATIC).
- **Layers on the shoulders:** L2 gives the FM-1's function buttons, R2 the knobs, both together
  the keyboard's root and scale. Function buttons stay down while held, and R2 latches them.
- **Zoom:** R2 + SELECT shows the FM-1's screen alone, as big as it fits.
- **Brick Pro:** the sticks turn the knobs, F1 goes back to the picker, F2 latches, and the
  slider switches between PLAY and NAVIGATE.
- **Your own layout per firmware:** remap any button in an on-device editor, saved next to the
  firmware's save.

### Sound and MIDI

- **USB MIDI keyboard:** plug one into the Brick and play the firmware.
- **The Brick as a USB MIDI instrument:** connected to a computer, it shows up as "FM-1 Brick",
  and a DAW plays it.
- **USB audio to the computer:** record the Brick's sound over the same cable.
- **USB DAC or headphones:** send the sound to a USB-C DAC instead of the Brick's output, or to
  both at once.
- **Latency setting:** Balanced, Stable (for firmwares that click) or Fast (about 25 ms less
  delay).

## Screenshots

<table>
<tr>
<td width="50%"><img src="docs/images/brick-front-white.jpg" alt="The KEYS strip on a white handheld"></td>
<td width="50%"><img src="docs/images/brick-desk-black.jpg" alt="The FUNCTION layer, the device on a desk"></td>
</tr>
<tr>
<td><img src="docs/images/ui/play-knobs.png" alt="The play screen with the knob strip"></td>
<td><img src="docs/images/ui/play-keys.png" alt="The play screen with the KEYS strip"></td>
</tr>
<tr>
<td><img src="docs/images/ui/function.png" alt="L2 held: the FM-1's function buttons"></td>
<td><img src="docs/images/ui/help-knobs.png" alt="The help map of the R2 layer"></td>
</tr>
<tr>
<td><img src="docs/images/ui/zoom.png" alt="Zoom: the FM-1's screen alone"></td>
<td><img src="docs/images/ui/menu.png" alt="The port menu"></td>
</tr>
</table>

<sub>The screens are drawn by the port itself (`FM1_RENDER`), with a made-up synth screen where a
firmware's LCD would be, so no firmware's screen is shown. The device is a 3D model in the style
of a Brick Pro ([docs/images/device/handheld.py](docs/images/device/handheld.py)), without its
maker's names and logos. The banner at the top puts two of those renders on the ports-list
artwork's scene ([port/art/cover.py](port/art/cover.py)).</sub>

## Install

You need a TrimUI Brick or Brick Pro running [KNULLI](https://knulli.org).

1. Download `FM-1-Brick-v1.1.1.zip` from the [latest release](../../releases/latest).
2. Unzip it onto the SD card's `roms/` share, so that you get `roms/ports/FM-1.sh` and
   `roms/ports/fm1/`. On the device the folder is `/userdata/roms/ports`.
3. Put your firmware packages (`.fwsc`) into `roms/ports/fm1/firmware/`, or skip this step and
   use the HUB tab later (it needs Wi-Fi).
4. In EmulationStation, update the game lists, then open **FM-1** under **Ports**.
5. Optional, for the cover art in the list: PortMaster picks up `ports/fm1/gameinfo.xml` itself.
   Without it, run this once over SSH while EmulationStation is running (it merges the entry
   into the list EmulationStation keeps, which then saves it):

   ```sh
   sed 's#\./#/userdata/roms/ports/#g' /userdata/roms/ports/fm1/gameinfo.xml |
     curl -s -X POST -H 'Content-Type: application/xml' --data-binary @- http://127.0.0.1:1234/addgames/ports
   ```

The port keeps its saves, logs and settings in `ports/fm1/`
([docs/configuration.md](docs/configuration.md)). To update, replace `FM-1.sh` and
`fm1/fm1-brick`; your firmware and saves stay as they are.

## Controls

| Brick | Nothing held (KNOBS) | Tap R2 (KEYS) | Hold L2 (FUNCTION) | Hold R2 | Hold L2 + R2 |
| --- | --- | --- | --- | --- | --- |
| D-pad up / down | turn the knob | E / D | GLO / SEL | turn the knob | scale |
| D-pad left / right | choose a knob | C / F | ALGORITHM | ALGORITHM | root key |
| Y X B A | four notes | G B A C | EDIT ENV FX LFO | KNOB1–4 | four notes |
| L1 / R1 | OCT- / OCT+ | OCT- / OCT+ | ARP / SEQ | MASTER | octave |
| START / SELECT | PLAY / HOME | PLAY / HOME | REC / SAVE | PLAY / zoom | menu / HOME |

MENU opens the port menu (help, customize buttons, mode, view, latency, sound, back to the
firmwares). Hold L2 or R2 for a moment and a map of that layer appears. The full reference,
including per-firmware layouts, is in [port/CONTROLS.md](port/CONTROLS.md).

## Compatibility

Measured on a Brick (KNULLI, 1.8 GHz while the port runs) with the PGO-built port: 60 s of played
notes each, steady state from 20 s after the firmware was chosen, every firmware at its real
240 MHz clock. "Missed" counts audio blocks the firmware did not write in time.

| Firmware | Speed (× real time) | Missed audio | Status |
|---|---|---|---|
| SHRUB v1.92 | 1.000 | 0 | ✅ |
| new SHRUB | 1.000 | 0 | ✅ |
| Baud Girl FM-1+VA v102 | 0.990 | 3 | ✅ |
| stock FM-1_015 | 0.994 | 2 | ✅ |
| Hortator 1.0.1 | 1.000 | 0 | ✅ |
| Felucca 1.8.5 | 1.000 | 0 | ✅ |
| SLOOP 2.8.5 | 1.000 | 0 | ✅ |
| DX747 0.1 | 0.999 | 0 | ✅ |
| OberVave 3.9 | 0.999 | 0 | ✅ |
| X0X 1.3.1 | 0.999 | 0 | ✅ (at 97–98 % CPU) |
| Melodee 1.6.1 | 0.867 | 0 | ⚠️ does not keep up yet |

A firmware from the hub that was never run here is marked "untested here". If it draws nothing
and plays nothing for 20 s, the port stops it and marks it "does not run". See
[Known issues](CHANGELOG.md#known-issues).

## Build from source

The port is cross-built on a Mac (Apple silicon) for `aarch64-unknown-linux-gnu` with Rust and
Zig as the linker. The short version:

```sh
# the core: upstream fm1-emu 80943d6 with this repository's patch, in build/core
# the build tree: engine/port/ copied into build/port, with core -> ../core
build/port/build.sh                         # a plain release build
build/port/build.sh "-Cprofile-use=…"       # a PGO build (train your own profile)
```

[docs/building.md](docs/building.md) has every step, the tools and the PGO recipe. On a Mac the
same source builds a desktop version for testing (`cargo build --release`, SDL2 from Homebrew),
and `FM1_TEST_SCRIPT` drives it from a script ([docs/testing.md](docs/testing.md)).

## Documentation

| Document | What it covers |
|---|---|
| [port/CONTROLS.md](port/CONTROLS.md) | Every control, the port menu, per-firmware layouts, MIDI and USB audio |
| [docs/hub.md](docs/hub.md) | The Firmware Hub client and the rules it follows |
| [docs/configuration.md](docs/configuration.md) | `FM1_*` switches and the files in `fm1/` |
| [docs/what-we-built.md](docs/what-we-built.md) | What this project adds to fm1-emu and what makes it fast |
| [docs/architecture.md](docs/architecture.md) | How the pieces fit: upstream, the engine, the port |
| [docs/building.md](docs/building.md) | Cross-building for the Brick, PGO, Mac builds |
| [docs/testing.md](docs/testing.md) | How correctness and speed are checked, and the rules for testing on a device |
| [docs/history.md](docs/history.md) | Timeline from the first benchmark to the current release |
| [port/UI-DESIGN.md](port/UI-DESIGN.md) | Design of the controls, the picker and the play screen |
| [engine/README.md](engine/README.md) | What the engine snapshot in `engine/` contains |

## FAQ

**Does this include any firmware?** No. The repository and the release contain no firmware, no
saves and nothing made from firmware. Load packages you got from their makers, or use the HUB tab.

**Does it work on other handhelds?** It is built for the TrimUI Brick and Brick Pro on KNULLI
(1024 × 768, Cortex-A53). Other ARM64 Linux handhelds with SDL2 may work but are untested.

**Is it the real firmware or a recreation?** The real firmware, emulated: the port runs the
firmware's own code on an emulated FM-1. It starts from Joakim Eriksson's
[fm1-emu](https://github.com/joakimeriksson/fm1-emu).

**Does it write anything to my FM-1?** No. It never talks to a hardware FM-1; saves stay on the
Brick.

## Contributing

Bug reports, firmware test results and pull requests are welcome. Please read
[CONTRIBUTING.md](CONTRIBUTING.md) first; it explains how to report a firmware that misbehaves
without sharing the firmware itself. This project follows a [code of conduct](CODE_OF_CONDUCT.md).
Security issues: see [SECURITY.md](SECURITY.md).

## Credits and licences

- **Allan Noer**, © 2026, MIT licence: everything in this repository not listed below as
  someone else's. That covers the `fm1-eng` engine, the Brick port and its UI, preset carry-over,
  per-firmware layouts, the Firmware Hub client, the test tools, the device model, and all
  changes to fm1-emu recorded in the patch files.
- **fm1-emu** by Joakim Eriksson, MIT licence, © 2026 Joakim Eriksson:
  <https://github.com/joakimeriksson/fm1-emu>. The engine reuses its `fm1-isa` crate unchanged and
  builds on `fm1-core` and `fm1-soc`, with the changes recorded in
  `engine/fm1-eng/engine-api.patch` and `engine/core-vs-upstream-80943d6.patch`. Any binary you
  distribute must carry fm1-emu's licence text (`licenses/fm1-emu-LICENSE`; the release includes it).
- **Firmwares** belong to their makers and are not part of this repository. The port shows each
  hub firmware's maker and repository.
- **The Firmware Hub**: the port uses its firmware list (`catalog.json`), licensed CC BY 4.0. The
  HUB tab credits it: "Firmware list: The Firmware Hub - https://thefirmwarehub.com", the licence,
  and what was changed (FM-1 entries only, texts cut to fit).
- **Fonts**: Barlow and Press Start 2P, both SIL Open Font License 1.1 (`port/font/`).
- **The play screen's layout** takes its idea from Roam-FM1's play screen
  (<https://aliencharm.github.io/Roam-FM1/>); none of its code is used.
- Rust crates: `sdl2`, `sha2`, `font8x8`, and `libc` in the engine.

M-VAVE, FM-1, TrimUI, Brick and KNULLI are names of their owners. This project is not affiliated
with or endorsed by any of them.
