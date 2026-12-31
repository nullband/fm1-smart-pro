# Configuration

The port is configured with environment variables, set in `port/FM-1.sh` or before it is started.
The defaults below are read from `port/FM-1.sh` and `engine/port/main.rs`. Where the launcher
sets a value the binary would not, both are given. Every launch writes a `Switches:` line to
`fm1.log` with what took effect.

## Launcher (`FM-1.sh`)

| Variable | Default | Effect |
|---|---|---|
| `FM1_SDL_VIDEODRIVER` | `mali` | Becomes `SDL_VIDEODRIVER`. KNULLI's TrimUI SDL2 build calls its backend `mali`. |
| `FM1_CPU_MAX` | on | Raises each CPU policy's `scaling_max_freq` to the chip's maximum for the session (KNULLI caps it at 1.608 of 1.8 GHz) and restores it on exit. `0` leaves it alone. |
| `FM1_KNULLI_LAYOUT` | set to `1` | Swaps A/B and X/Y back to the labels printed on the Brick (KNULLI maps them by position). |
| `FM1_THREADED_CORE1` | `1` (binary: off) | Core 1 on its own worker thread. |
| `FM1_EMU_CPU` / `FM1_CORE1_CPU` | `2` / `3` (binary: unpinned) | CPU for the emulator thread and for core 1's worker. |
| `FM1_PREBOOT` | `1` | Boot up to two firmwares behind the picker. `seq`: one after the other. `0`: boot a firmware only when chosen. |
| `FM1_PREBOOT_WARM` | `0` | `n`: once a prebooted firmware is ready, play it n muted notes so that their code is compiled too. Off, because the firmware has then heard keys nobody pressed. |

## Engine choice

| Variable | Default | Effect |
|---|---|---|
| `FM1_ENGINE` | engine | `upstream` or `0`: upstream's emulator with its JIT (the old path). `eng` or `1`: the engine (the default anyway). |
| `FM1_ENG_CORE1` | on | `0`: core 1 runs on the interpreter instead of its own engine. |
| `FM1_ENG_REP` | on | `0`: `rep` loop bodies through the interpreter. |
| `FM1_ENG_PROF` | off | Sample every 1 ms of CPU time whether the emulator thread is in translated code, and report it in the `Engine:` line. |
| `FM1_MHZ` | 240 | Guest clock in MHz (40–480) for every firmware. |
| `FM1_SLICE` | 1024 (`FM-1.sh`: 2048) | Instructions core 0 runs before core 1 gets its turn (at least 64). More means fewer hand-overs. |
| `FM1_NO_JIT` | off | Set: upstream's interpreter instead of its JIT (upstream path). |

With the engine on, the port also sets `FM1_CORE1_THROUGH=0` unless it is set, so that core 1's
worker batches calls the same way for every firmware.

## Threads, audio and display

| Variable | Default | Effect |
|---|---|---|
| `FM1_PIN` | on | `0`: no pinning and no priority changes at all. |
| `FM1_NICE` | `-10` | Nice value of the emulator and core 1 threads. `0` leaves it. |
| `FM1_RT` | off | `1`–`99`: `SCHED_FIFO` at that priority instead of nice. Only with threads pinned to cores of their own. |
| `FM1_PREBOOT_NICE` | `10` | Nice value of the second firmware booting behind the picker. |
| `FM1_PREBOOT_MIN_MS` / `FM1_PREBOOT_CAP_MS` | 7000 / 40000 | Earliest guest time a preboot counts as ready, and the guest time at which it counts as ready regardless. |
| `FM1_SDL_CPUS` | off | `a,b,…` or `auto`: keep SDL's and the audio client's threads on these CPUs, or off the emulator's. No gain was measured. |
| `FM1_AUDIO_SAMPLES` | from Latency (`1024`) | Audio device buffer in frames (64–8192). Overrides the port menu's Latency (Fast 512, Balanced 1024, Stable 2048). |
| `FM1_AUDIO_OUT` | from Sound (`brick`) | `brick`, `usb` or `both`: where the sound goes. Overrides the port menu's Sound. |
| `FM1_AUDIO_DEVICE` | a name with USB | Part of the SDL audio device name used as the USB DAC. |
| `FM1_AUDIO_LEAD_MS` | `40` | How far ahead of the device the emulator keeps the audio. |
| `FM1_AUDIO_LEAD_MAX_MS` | `80` | The lead grows by 5 ms each time the queue runs empty, up to this. At or below the lead, the lead stays fixed. |
| `FM1_BOOT_AHEAD` | `0` | `1`: every firmware's boot runs unpaced and muted until it keeps ahead of real time. |
| `FM1_FPS` | `30` | Most LCD frames drawn a second (1–60). |
| `FM1_SDL_SLEEP_US` | `4000` | The SDL loop's sleep (100–20000 µs). |
| `FM1_WINDOWED` | off | Set: a window instead of full screen (desktop testing). |

## Features

| Variable | Default | Effect |
|---|---|---|
| `FM1_CONTROLS` | layers | `classic`: the button mapping from before the layers. |
| `FM1_WATCHDOG_SECS` | `20` | A firmware that has drawn nothing and played nothing this long after its start is stopped and marked "does not run". `0`: off. |
| `FM1_HUB_NET` | on | `0`: no network use at all. The HUB tab shows only the list kept on the device. |
| `FM1_HUB_URL` | the hub's `catalog.json` | Another address for the list (testing, also `file://`). |
| `FM1_MIDI` | on | USB MIDI keyboard: notes play the panel's keys, and everything else goes to MIDI IN. `midi`: notes go to MIDI IN too. `0`: off. |
| `FM1_USB_MIDI` | on | `FM-1.sh`: while FM-1 runs, the Brick is a USB MIDI device ("FM-1 Brick") for a computer on its USB-C port ([CONTROLS.md](../port/CONTROLS.md)). `0`: never. |
| `FM1_USB_AUDIO` | on | `FM-1.sh` and the port: the same USB device is also an audio input on the computer, carrying what FM-1 plays (44.1 kHz, 16 bit, stereo). `0`: MIDI only. |
| `FM1_MIDI_DEV` | auto | A fixed device path instead of `/dev/snd/midiC*D*` (testing: a FIFO). |
| `FM1_WARM` | on | Warm lists (upstream path only). `0`: none applied, recorded or written. |
| `FM1_WARM_CAP` | `60000` | Entries kept in a warm list. |
| `FM1_DIAG` | on | `0`: leave the "where the time went" lines out of the log. |

## Testing switches

`FM1_RENDER=<folder>`: draw the documentation's UI pictures (BMP) into the folder, without SDL and
without a firmware (a made-up synth screen stands in for the LCD), then quit.

`FM1_AUTOSTART=<index>[,<index>…]` (play packages by name order, then quit),
`FM1_AUTOSTART_DELAY_MS`, `FM1_RUN_SECS`, `FM1_TEST_BACK_SECS`, `FM1_TEST_KEYS`
(`play`, `slow`, `use`, `seq:<key>@<ms>,…`, `none`, or any other value for three held notes, each
optionally `+<key>` to tap a key first), `FM1_TEST_PAD`, `FM1_TEST_SCRIPT`, `FM1_TEST_DEAD`,
`FM1_UNPACED`, `FM1_NO_LCD`, `FM1_LCD_FULL`, `FM1_LCD_TEST`, `FM1_PMU`, `FM1_PREBOOT_TRACE`. Each
is described where it is read in `engine/port/main.rs`.

The port's core and the engine read more switches: the HLE pieces (`FM1_HLE`, `FM1_HLE_LCD`,
`FM1_HLE_SCAN`, `FM1_HLE_TIMER`, `FM1_HLE_C1SPIN`, …, all on by default, `0` off),
`FM1_CORE1_SLEEP_US` (default 300 µs of spinning before core 1's worker parks),
`FM1_CORE1_REARM` (default 64), `FM1_IRQ_TRACE`, and the engine's diagnosis switches `ENG_PF`,
`ENG_FLUSH_EVERY` and similar. See `engine/core-vs-upstream-80943d6.patch` and
`engine/fm1-eng/crates/fm1-eng/src/`.

## Files in `fm1/` on the device

`/userdata/roms/ports/fm1/`, the folder passed to the binary:

| Path | What |
|---|---|
| `fm1-brick` | The port binary. |
| `firmware/*.fwsc` | Your firmware packages. Downloads from the hub land here too. Files starting with a dot are not listed: an unfinished download is `.fm1-get-<id>.part`. |
| `saves/<sha256>.flash` | The flash save (1 MiB) of the package with that sha256. Written when you leave a firmware, only if the flash changed. |
| `saves/<sha256>.controls` | That firmware's button layout, plain text ([CONTROLS.md](../port/CONTROLS.md)). |
| `saves/<sha256>.carry` | The answer to "take presets from another version?": `from<TAB>sha<TAB>name<TAB>time`, or `none`. Asked once per firmware. |
| `saves/<sha256>.name` | The firmware's file name and hub id, written beside every save, so that a save whose firmware was deleted can still be offered to a later version. |
| `saves/<sha256>.warm` | Warm list: what sessions compiled (upstream path only). |
| `hub/catalog.json`, `hub/catalog.fetched` | The hub's list as last read, and when it was read (Unix time). |
| `hub/installed.tsv` | Packages known as the hub's: sha256, id, version, file, `1` if downloaded here. Used for "update available" and "withdrawn". |
| `fm1.last` | File name of the firmware chosen last. It is listed first and prebooted on the emulator's CPUs. |
| `fm1.runs` | One line per firmware: sha256, time, `ok`/`fail`, speed in hundredths of real time, note. Shown in the picker as "ran 0.98x", "does not run" or "not tried". |
| `fm1.log`, `fm1.log.1` … `fm1.log.4` | This launch's log and the four before it, rotated by `FM-1.sh`. |

| `input.conf` | Optional. Overrides the input codes for F1, F2 and the slider, and sets `leds = off/auto/on` ([CONTROLS.md](../port/CONTROLS.md#f1-f2-the-slider-and-the-leds-fm1inputconf)). Without it the port uses the Brick Pro's codes it finds itself. |
| `ui.ini` | The port's settings: `coach = seen` (the one-time hint was shown), `latency = balanced\|stable\|fast`, `output = brick\|usb\|both`, `view = controls\|zoom`. |
| `LICENSE.txt`, `LICENSE-fm1-emu.txt`, `OFL-Barlow.txt`, `OFL-PressStart2P.txt` | The licences that go with the binary: this project's (MIT), fm1-emu's (MIT) and the picker fonts' (SIL OFL 1.1). |

Button layouts live in the per-firmware `.controls` files.
