<h1 align="center">Eastwest Fab Four - 1960s Band Virtual Instrument on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-4c9a2a?style=flat" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1668b0?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2b8a3e?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-2026-7e57c2?style=flat" alt="Release 2026"></p>

<p align="center"><i>Eastwest Fab Four - Beatles-style drum kit, vintage guitar tones, period amp models, 1960s arrangement plugin</i></p>

<p align="center"><img src="./assets/cover.png" alt="Eastwest Fab Four on Windows, reference page banner" width="100%"></p>

<h2 align="center">Windows 10/11 Setup Guide</h2>
​
<p align="center">
  <a href="https://vargasbhavesh838.github.io/eastwest-fab-four/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## What's new in the latest release

* Added a Ringo kit room-mic blend control on the Mixer page with independent close, overhead, and room faders.
* Fixed a note-off bug where sustained Mellotron flute patches in the Keys folder could hang after host transport stop.
* Improved streaming performance for the Abbey Road drum library, cutting initial load time by roughly 30 percent on sample drives.
* Removed the legacy 32-bit VST2 wrapper from the installer, leaving VST3 and AAX as the supported plugin formats.
* Updated the bundled convolution engine to version 4.2 for lower CPU use on vintage plate and chamber reverb presets.

## Recent releases

| Version | Date | Highlights |
| --- | --- | --- |
| 2026.3 | 2026-02-18 | Room-mic blend control, Mellotron note-off fix, faster drum load |
| 2026.2 | 2025-11-04 | Rickenbacker bass articulation update, new chamber presets, CPU fixes |
| 2026.1 | 2025-08-21 | VST3 default install, reworked Mixer page, 64-bit only build |
| 2025.4 | 2025-04-09 | Hofner bass round-robin expansion, tape saturation module, crash fixes |
| 2025.3 | 2024-12-12 | Four-piece kit re-sampling, amp model recall fix, browser search |

## Core features

* Four-piece drum kit emulation with separate kick, snare, rack tom, and floor tom articulations and round-robin hits.
* Vintage guitar and bass tones sampled from period instruments, including hollow-body, solid-body, and violin-bass models.
* Period-accurate microphone and amp models covering ribbon, condenser, and dynamic capsules with selectable cabinet impulse responses.
* Articulation switching for muted, open, and choked drum hits plus bass pick and finger playing styles.
* Built-in Mixer page with per-instrument level, pan, room blend, and send controls for plate, chamber, and tape echo.
* MIDI learn and host automation for every macro knob, kit piece, and amp parameter.
* Standalone, VST3, and AAX plugin formats for Windows 10 and Windows 11, 64-bit only.
* Preset browser with tagged searches across kits, guitar rigs, bass rigs, and full arrangement templates.

## Migration from previous versions

Version 2026.1 moved the plugin to 64-bit only and dropped the legacy 32-bit VST2 wrapper, so projects that reference the old VST2 DLL will need their plugin instance replaced with the VST3 version. Settings and preset folders moved from `Documents\Eastwest\FabFour` to `Documents\Eastwest\FabFour 2026`, and the old flat kit preset format (`.ffk`) is no longer read directly.

To upgrade, run the 2026.3 installer over the existing installation, then open the Settings page and use Import Legacy Presets to convert `.ffk` files into the new `.ffkit` format. Back up the old `Documents\Eastwest\FabFour` folder first, since the converter writes converted presets to the new location and leaves the originals untouched.
​
## FAQ

### Can I load my old Fab Four drum kits in version 2026.3?

Yes, after conversion. Use Import Legacy Presets on the Settings page to turn `.ffk` kit files into `.ffkit` files, then rescan the browser.

### Does the plugin still run inside 32-bit hosts?

No. Starting with 2026.1 the plugin ships as 64-bit VST3 and AAX only, so a 32-bit host or bridge is required for older DAWs.

### Where are presets and settings stored after the 2026 update?

They live under `Documents\Eastwest\FabFour 2026`. The previous `FabFour` folder is left in place for reference and can be deleted once conversion is done.

### Can I blend the room mics separately from the close mics on the drum kit?

Yes. The Mixer page exposes close, overhead, and room faders per kit piece, with a master room blend that can be automated from the host.
​
## Notes

Eastwest Fab Four is a virtual instrument from Eastwest Sounds. Beatles, Abbey Road, Rickenbacker, Hofner, and Mellotron are trademarks of their respective owners and are referenced only to describe modeled tones and instruments. Windows is a trademark of Microsoft Corporation.

<!-- m:f6244c7eac -->
