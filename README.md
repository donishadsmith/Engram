# Engram

[![Run Tests](https://github.com/donishadsmith/Engram/actions/workflows/test.yml/badge.svg)](https://github.com/donishadsmith/Engram/actions/workflows/test.yml)
[![Publish](https://github.com/donishadsmith/Engram/actions/workflows/build.yml/badge.svg)](https://github.com/donishadsmith/Engram/actions/workflows/build.yml)
![Platform Support](https://img.shields.io/badge/Platform_Support-Linux%20|%20macOS%20|%20Windows-blue)

[Features](#features) | [Usage](#usage) | [Linux Dependencies](#linux-dependencies) | [Sony Controllers on Windows](#sony-controllers-on-windows) | [File Locations](#file-locations) | [References](#references)

A Game Boy Advance, Game Boy/Game Boy Color, and extremely WIP PS1 emulator.

<table align="center">
  <tr>
  <td align="center" valign="top">
    <img src="assets/mmbn6.gif" width="250">
    <br>Mega Man Battle Network 6 (GBA)
    <br><em>with a little rewind</em>
  </td>
    <td align="center" valign="top">
      <img src="assets/pkmn_emerald.gif" width="250">
      <br>Pokemon Emerald (GBA)
    </td>
    <td align="center" valign="top">
      <img src="assets/hamtaro.gif" width="250">
      <br>Hamtaro Ham Ham Heartbreak (GBA)
    </td>
  </tr>
  <tr>
    <td align="center">
      <img src="assets/shantae.png" width="250">
      <br>Shantae (GBC)
    </td>
    <td align="center">
      <img src="assets/pkmn_crystal.png" width="250">
      <br>Pokemon Crystal (GBC)
    </td>
    <td align="center">
      <img src="assets/kirby.png" width="250">
      <br>Kirby's Dream Land (GB)
    </td>
  </tr>
</table>

https://github.com/user-attachments/assets/f0f28677-94f4-428d-a515-91e8717f488d

<p align="center"><sub>All game screenshots, GIFs, and video above were captured with Engram's built-in capture tools</sub></p>

## Features
**Systems**
- Game Boy and Game Boy Color: MBC1, MBC2, MBC3 with RTC, MBC5, and HuC1 cartridges
- Game Boy Advance: SRAM, Flash, EEPROM, RTC, solar sensor, and GPIO cartridges

PlayStation 1 is extremely WIP.

**Frontend**
- Save states and game saves
- Rebindable keyboard, hotkey and controller inputs
- Controller rumble
- Screenshots, GIFs, and video recordings
- Adjustable speed from 0.25x slow motion to 10x fast forward
  - Most GBA games reach 10x on a recent laptop CPU (around a Ryzen 7 8840U or better, wattage willing). Low-power modes or anything that starts with Tony Hawk may top out lower. GBA optimizations are a work in progress.
- Rewind (up to 15 minutes [because why not] if rewind is second-based and up to 900 frames if frame-based, enabled per system in Settings)
  - Snapshots are captured approximately once per second of active gameplay, regardless of emulation speed (i.e., 5 minutes of rewind history is the at 1x is still 5 minutes of rewind history at 10x).
- Solar sensor slider for Boktai
- Settings saved in [`config.toml`](https://github.com/donishadsmith/Engram#file-locations)

**Debuggers** (GBA only for now)
- Video: backgrounds, sprites, palettes, and register state
- Audio: per-channel visualization and register state

<table align="center">
  <tr>
    <td align="center">
      <img src="assets/debug1.png" width="290">
      <br>Display and interrupt state
    </td>
    <td align="center">
      <img src="assets/debug2.png" width="290">
      <br>Background layers
    </td>
    <td align="center">
      <img src="assets/debug3.png" width="290">
      <br>Sprites (OAM)
    </td>
  </tr>
</table>

**Lua scripting** (`F8` or Tools menu)
- Breakpoints and read/write watchpoints with width, target/compare, change, and accessor filters
- Per-frame, breakpoint, and watchpoint callbacks
- Read and write memory by domain and CPU registers by name
- Set controller inputs and pause after a number of cycles
- Memory snapshots, restore, and rewind
- Scripts run as coroutines, so they can pause, step, reset, and wait on the emulator mid-script
- Built-in editor and console ("Lua Lab")

<p align="center">
  <img src="assets/lab.png" width="800">
  <br><sub>Logging writes to Pokemon Crystal's species byte after a previous script modified RAM to make the best Pokemon and cutest mythical Pokemon (Celebi) shiny</sub>
</p>

## Usage
```bash
git clone https://github.com/donishadsmith/Engram
cd Engram
cargo run --release
```

**Note**:
- Video recording requires [ffmpeg](https://ffmpeg.org/download.html) in your `PATH`.
- Can download pre-built executables [here](https://github.com/donishadsmith/Engram/releases/latest).


### Linux Dependencies
Additional dependencies for audio (cpal), rendering/windowing (macroquad) and controllers (gilrs) are required:

```bash
# debian and ubuntu
apt install pkg-config libx11-dev libxi-dev libgl1-mesa-dev libasound2-dev libudev-dev libwayland-dev

# fedora
dnf install libX11-devel libXi-devel mesa-libGL-devel alsa-lib-devel

# arch linux
pacman -S pkg-config libx11 libxi mesa-libgl alsa-lib
```

### Sony Controllers on Windows
Inputs work with no additional software, but rumble does not. Use [Ds4 Windows](https://ds4-windows.com/download/) to present the controller as an Xbox 360 controller and leave "Hide DS4 Controller" off.

## File Locations
Default locations use your platform's standard directories (via [`dirs`](https://docs.rs/dirs/latest/dirs/)). Save and recording locations can be changed under *Settings* -> *Choose Data Locations*.

|   | Linux | macOS | Windows |
|---|-------|-------|---------|
| **Game saves and save states**<br>`{system}/saves/` and `{system}/states/` | `$XDG_DATA_HOME/Engram/` or<br>`$HOME/.local/share/Engram/` | `$HOME/Library/Application Support/Engram/` | `%AppData%\Engram\` |
| **Settings**<br>`config.toml` | `$XDG_CONFIG_HOME/Engram/` or<br>`$HOME/.config/Engram/` | `$HOME/Library/Application Support/Engram/` | `%AppData%\Engram\` |
| **Screenshots and GIFs** | `$XDG_PICTURES_DIR` | `$HOME/Pictures` | `%UserProfile%\Pictures` |
| **Videos** | `$XDG_VIDEOS_DIR` | `$HOME/Movies` | `%UserProfile%\Videos` |

## References
I heavily relied on the prior work of the emulation development community while developing my own emulators. In particular, [mGBA](https://github.com/mgba-emu/mgba), [NanoBoyAdvance](https://github.com/nba-emu/NanoBoyAdvance), [rustboyadvance-ng](https://github.com/michelhe/rustboyadvance-ng), [retroboy](https://github.com/smparsons/retroboy), [SameBoy](https://github.com/LIJI32/SameBoy), [Pan Docs](https://gbdev.io/pandocs/), and [GBATEK](https://problemkaputt.de/gbatek.htm) were incredibly helpful. The full list of emulators, documentation, and articles used is in [REFERENCES.md](REFERENCES.md).
