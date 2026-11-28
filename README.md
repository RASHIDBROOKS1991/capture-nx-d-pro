<h1 align="center">Capture Nx D Pro - Non-Destructive RAW Photo Editor on Windows 10/11</h1>

<p align="center"><i>A Windows photo workflow application for photographers, retouchers, and studio operators who edit RAW and JPEG files with stacked, reversible adjustments. This page documents requirements, configuration paths, format handling, shortcuts, CLI flags, and fault isolation steps.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-166534?style=flat" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0a65c2?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7e57c2?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-1668b0?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-7c3aed?style=flat" alt="Release v1.0"></p>

<p align="center"><img src="./assets/cover.png" alt="Capture Nx D Pro on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://rashidbrooks1991.github.io/capture-nx-d-pro/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## Table of Contents

<p align="center"><a href="#overview">Overview</a> &nbsp;|&nbsp; <a href="#requirements">Requirements</a> &nbsp;|&nbsp; <a href="#key-features">Key Features</a> &nbsp;|&nbsp; <a href="#configuration">Configuration</a> &nbsp;|&nbsp; <a href="#format-comparison">Format Comparison</a> &nbsp;|&nbsp; <a href="#keyboard-shortcuts">Keyboard Shortcuts</a> &nbsp;|&nbsp; <a href="#command-line-options">Command-Line Options</a> &nbsp;|&nbsp; <a href="#troubleshooting">Troubleshooting</a> &nbsp;|&nbsp; <a href="#faq">FAQ</a> &nbsp;|&nbsp; <a href="#notes">Notes</a></p>

## Overview

Capture Nx D Pro is an installed Windows desktop application for developing RAW captures and finishing JPEG deliverables. Adjustments are stored as a non-destructive edit list attached to each file, and the renderer applies that list at export time.

### What It Does

Reads camera RAW and JPEG input, applies stacked adjustments (exposure, white balance, curves, local masks, sharpening, noise reduction), and writes rendered output to TIFF, JPEG, PNG, or the source RAW's embedded preview pipeline. Edits are written to a sidecar or catalog record, never baked into the original at edit time.

### Who It Is For

Studio and event photographers processing whole shoots, retouchers who need repeatable adjustment stacks, and print or web producers who export to fixed specifications. Batch operations assume folder-level workflows rather than single-image retouching.

### What Ships in the Build

The installer places the main editor binary, the batch renderer CLI (`nxdc.exe`), a catalog/sidecar service, ICC and camera profile data, and a shell extension for context-menu convert-and-export. Presets and workspace layouts are staged under the user profile on first launch.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 21H2 (64-bit) | Windows 11 23H2 or later |
| CPU | 4-core x64, SSE4.2 | 8-core x64 with AVX2 |
| RAM | 8 GB | 16 GB or more for 45 MP+ RAW |
| GPU / display | DirectX 11 capable, 1920x1080 | Discrete GPU, 2560x1440, 10-bit panel |
| Storage | 20 GB free for app and cache | NVMe SSD, 100 GB+ scratch for batch renders |
| Camera support | Built-in profile list only | Current camera profile pack installed |

## Key Features

* **Non-Destructive Edit Stack** , stores every adjustment as an ordered, toggleable step that re-renders on demand.
* **Folder Batch Rendering** , queues whole directories and applies a shared adjustment recipe or per-file stacks.
* **RAW and JPEG Parity** , applies the same adjustment model to both input types with JPEG-aware sharpening limits.
* **Local Adjustment Masks** , paints and gradients restrict edits to defined regions without duplicating the file.
* **Export Targets** , writes print-ready TIFF with embedded ICC or web-sized JPEG and PNG with configurable resampling.
* **Preset Libraries** , saves and reapplies adjustment groups across shoots and catalogs.
* **Sidecar Editing** , keeps edits in portable sidecar files so folders move between machines intact.
* **GPU-Accelerated Preview** , offloads preview rendering while the final render stays deterministic on CPU.

## Configuration

| Path | Purpose |
|---|---|
| `%LOCALAPPDATA%\CaptureNxDPro\Cache` | Preview and thumbnail cache, safe to delete when the app is closed |
| `%APPDATA%\CaptureNxDPro\settings.json` | User preferences, keybinds, and render defaults |
| `%APPDATA%\CaptureNxDPro\Presets` | Saved adjustment presets and workspace layouts |
| `%PROGRAMDATA%\CaptureNxDPro\Profiles` | Shared camera and ICC profiles available to all users |
| `%LOCALAPPDATA%\CaptureNxDPro\Logs` | Rolling diagnostic logs for renderer and catalog service |
| `%PROGRAMDATA%\CaptureNxDPro\Catalog` | Default catalog database location for managed libraries |

| Setting | Default | Notes |
|---|---|---|
| `render.threads` | Auto (physical cores) | Cap CPU use during background batch renders |
| `preview.gpuAcceleration` | Enabled | Disable to isolate GPU driver render artifacts |
| `export.format` | TIFF 16-bit | Options: TIFF, JPEG, PNG, original-embedded preview |
| `update.channel` | Stable | Switch to Beta for early camera profile support |
| `log.level` | Info | Set to Debug before filing a renderer report |
| `startup.restoreWorkspace` | Enabled | Reopens last catalog and panel layout |
| `sidecar.writeMode` | Adjacent to source | Alternative: catalog-only storage |

## Format Comparison

| Format | Bit depth | Typical export speed (24 MP, 8-core) | Disk per image | When to pick |
|---|---|---|---|---|
| TIFF 16-bit | 16 | 1.8 s | 140 MB | Print masters and further external editing |
| JPEG | 8 | 0.4 s | 6 MB | Web galleries and client proofs |
| PNG | 8 or 16 | 1.1 s | 48 MB | Screenshots, overlays, lossless web assets |
| Source RAW | Camera native | 0.2 s | 25-60 MB | Delivering the untouched capture with sidecar |

## Keyboard Shortcuts

| Action | Shortcut |
|---|---|
| Open folder as catalog | `Ctrl+O` |
| Import adjustments from sidecar | `Ctrl+Shift+O` |
| Toggle before/after preview | `\` |
| Add new adjustment step | `Ctrl+Shift+A` |
| Toggle selected step on or off | `Space` |
| Fit image to window | `Ctrl+0` |
| Zoom to 100 percent | `Ctrl+1` |
| Export current image | `Ctrl+E` |
| Open batch render queue | `Ctrl+B` |
| Copy adjustment stack to clipboard | `Ctrl+Shift+C` |

## Command-Line Options

| Flag | Argument | Purpose |
|---|---|---|
| `--input` | path or folder | Source file or directory for batch rendering |
| `--output` | folder | Destination directory for rendered files |
| `--format` | `tiff`, `jpeg`, `png` | Output format override |
| `--preset` | name or file | Apply a saved preset or `.nxpreset` file |
| `--sidecar` | `read`, `write` | Control sidecar ingestion or emission |
| `--threads` | integer | Limit renderer worker threads |
| `--overwrite` | none | Replace existing outputs in the destination |
| `--log-level` | `info`, `debug` | Verbosity for the renderer log |

```bash
nxdc.exe --input "D:\Shoots\2024-06-Wedding" --output "E:\Deliverables" --format jpeg --preset "Web-2000px" --threads 6
```

| Exit Code | Meaning |
|---|---|
| 0 | All files rendered successfully |
| 1 | One or more files skipped (unsupported or corrupt) |
| 2 | Invalid argument or unresolvable preset |
| 3 | Output directory write failure |
| 4 | Renderer aborted by license or profile error |

## Troubleshooting

### Preview Renders Black or Garbled

GPU-accelerated preview shows black frames or color banding while exports look correct.
1. Set `preview.gpuAcceleration` to `false` in `settings.json` and relaunch.
2. Delete the contents of `%LOCALAPPDATA%\CaptureNxDPro\Cache` with the app closed.
3. Update the display driver to the vendor's current stable release.
4. Re-enable acceleration and confirm the artifact is gone; if not, keep it disabled.

### Batch Export Stalls at a Single File

The render queue stops advancing and stays on one filename indefinitely.
1. Note the stuck filename and open it directly in the editor.
2. Check whether its sidecar is corrupted; move the sidecar aside and re-render.
3. Confirm the output folder has write access and free space.
4. Set `--threads` to a lower value and rerun the queue for that folder.

### Camera RAW Is Rejected as Unsupported

A recently released camera body loads as an unsupported or preview-only file.
1. Check the installed profile pack version under `%PROGRAMDATA%\CaptureNxDPro\Profiles`.
2. Switch `update.channel` to Beta and check for a camera profile update.
3. Import the vendor profile manually if the pack is not yet published.
4. Fall back to DNG conversion externally until native support lands.

### Sidecar Edits Do Not Follow the Folder

Adjustments appear missing after moving a shoot to another drive or machine.
1. Verify `sidecar.writeMode` is set to adjacent-to-source, not catalog-only.
2. Confirm sidecar files moved with the images by listing hidden `.nxd` files.
3. Re-import via `Ctrl+Shift+O` against the new folder location.
4. If the catalog was the only store, migrate the catalog database before moving.

## FAQ

### Can I keep adjustments off the source disk entirely?

Yes. Set `sidecar.writeMode` to catalog-only and edits are stored in the catalog database under `%PROGRAMDATA%\CaptureNxDPro\Catalog`. This trades portability for a cleaner source folder; back up the catalog along with your images.

### Does the batch renderer respect per-file stacks?

`nxdc.exe` reads each file's sidecar by default and applies its stack. Passing `--preset` overrides the sidecar stack for the whole run unless `--sidecar read` is set, in which case presets apply only to files lacking sidecars.

### How do I reproduce an export exactly on another machine?

Copy the sidecar files, the camera and ICC profiles from `%PROGRAMDATA%\CaptureNxDPro\Profiles`, and the preset definitions. Match `render.threads` and output format, since resampling settings are stored per preset rather than globally.

## Notes

Capture Nx D Pro is an independent product; camera brand names, RAW format names, and ICC profile trademarks belong to their respective owners. Feature availability can change between stable and Beta channels, so verify behavior against the installed build before relying on it in production.