<h1 align="center">Steinberg Wavelab Elements 12 - Stereo Audio Editing and Mastering for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-3fb950?style=flat&labelColor=24292e" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-3178c6?style=flat&logo=windows&logoColor=white&labelColor=24292e" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6f42c1?style=flat&labelColor=24292e" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-4c9a2a?style=flat&labelColor=24292e" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-ea580c?style=flat&labelColor=24292e" alt="Version 2026.1"></p>

<p align="center"><i>Steinberg Wavelab Elements 12 - spectral repair, loudness metering, batch processing, audio restoration</i></p>
​
<p align="center"><img src="./assets/cover.png" alt="Steinberg Wavelab Elements 12 on Windows, reference page banner" width="100%"></p>

<h2 align="center">🛠️ Install on Windows 10/11</h2>

<p align="center">
  <a href="https://shaneozkan.github.io/steinberg-wavelab-elements-12/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## What's new in the latest release

* Added spectral repair brushes in the Spectrogram editor for removing clicks, hum and tonal noise from stereo files without redrawing the full selection.
* Fixed a bug where batch processing jobs using the Loudness Normalizer wrote files at half the expected peak level when the source was a 24-bit WAV.
* Improved waveform redraw speed by roughly 30 percent on long 96 kHz stereo files by caching peak overviews in the project folder.
* Removed the legacy VST 2 effect scan path from File > Preferences > Audio, since all bundled processors now load through the VST 3 host.
* Updated the bundled loudness meter to the current EBU R128 implementation, adding true peak and short-term readouts in the Meter window.

## Recent releases

| Version | Date | Highlights |
|---|---|---|
| 12.2.1 | 2026-02-11 | Spectral repair brush fixes, batch loudness fix, faster waveform redraw |
| 12.2.0 | 2025-12-09 | Spectral repair brushes, VST 3 host only, EBU R128 meter update |
| 12.1.3 | 2025-10-21 | FLAC 24-bit import fix, montage marker alignment, DDP export patch |
| 12.1.0 | 2025-08-14 | New batch presets, side-chain gain, improved undo history depth |
| 12.0.2 | 2025-06-27 | First 12.x maintenance build, ASIO buffer fix, missing presets restored |

## Core features

* Edit and master stereo audio in a two-channel waveform or montage layout with sample-accurate positioning.
* Repair damaged recordings with spectral repair tools for eliminating clicks, hum, hiss and clipped peaks.
* Meter program loudness, true peak and short-term levels against EBU R128 targets.
* Process whole folders of files through saved batch jobs with format conversion, trimming and normalization.
* Export to WAV, AIFF, MP3, FLAC and DDP for CD mastering, with dithering on format conversion.
* Import and export 24-bit and 32-bit float files without resampling unless explicitly requested.
* Undo and redo across editing and repair operations, with adjustable history depth in Preferences.
* Run ASIO or WASAPI audio drivers for monitoring and real-time preview during editing.

## Migration from previous versions

Version 12 drops the VST 2 plug-in scan, so any third party VST 2 effects you relied on in version 11 will no longer appear in the effects list; check for VST 3 builds before upgrading. Project and montage files saved in version 11 open in version 12 without conversion, but once you save them in 12 they cannot be reopened in 11. Preferences have moved from the per-user AppData folder to the shared Steinberg settings path, so custom keyboard shortcuts and the audio device selection need to be rechecked after first launch.

Before installing, export your batch jobs from version 11 via File > Export Batch Jobs and copy your custom presets folder to a backup location. Run the version 12 installer, then use File > Import Batch Jobs and File > Preferences > Preset Management to bring the backups back in. Existing project and montage files can be opened directly; keep the version 11 installer available until you have confirmed all your saved jobs and presets load correctly.

## FAQ

### Does version 12 still open montages created in version 11?
​
Yes. Montage and audio project files from version 11 open directly in version 12. Saving them in the new format is one way, and version 11 cannot read the result, so keep a copy of the originals until you are finished working on them.
​
### Where did my third party VST 2 effects go?

Version 12 only loads VST 3 plug-ins. Effects that shipped as VST 2 no longer appear in the effects list. Install a VST 3 build of the same plug-in, rescan under File > Preferences > Audio, and it will show up again.

### How do I move my batch jobs and presets to a new Windows machine?
​
On the old machine, export the batch jobs and copy the presets folder to a USB drive or network share. On the new machine, install version 12, import the batch jobs, and add the presets folder through Preset Management.

### Can I export a mastered stereo file straight to DDP for CD pressing?

Yes. The DDP export option is available in the montage window under File > Export. Set the target loudness and dithering in the export dialog before writing the DDP image and the accompanying cue data.

## Notes

Steinberg and WaveLab are trademarks of Steinberg Media Technologies GmbH. Windows is a trademark of Microsoft Corporation. Product names and features described here refer to the Windows release of Steinberg Wavelab Elements 12 only.

<!-- m:28a5c1f24e -->

