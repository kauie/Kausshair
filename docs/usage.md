# Kausshair guide

A native Rust crosshair app for Windows, with optional VALORANT spray guides and static color grading. Made by [@kauie](https://github.com/kauie).

**Rust preview 0.6.1.** Build from source for the current interface and mode selector. The existing [v1.1.0 release](https://github.com/kauie/Kausshair/releases/tag/v1.1.0) contains the earlier C app.

![Kausshair crosshair settings with an actual-size preview and sidebar controls](rust-crosshair.png)

> [!CAUTION]
> **Use at your own risk.** Overlays and spray guides may break game or tournament rules and lead to account penalties. Anti-cheat compatibility is unverified. Check your game's rules; if unsure, don't use it. Riot's [VALORANT developer policy](https://developer.riotgames.com/docs/valorant) lists certain real-time performance guides as unapproved.

## Open the app

Install Rust stable and the Windows build tools described under [Build and check](#build-and-check), then run in PowerShell:

```powershell
git clone https://github.com/kauie/Kausshair.git
cd Kausshair
.\build.ps1 -Test
```

1. Close older Kausshair and Outline Lab apps so their shortcuts are available.
2. After building, open **build\Kausshair.exe**. In a local Rust test package, open **Kausshair.exe** from its extracted folder.
3. Choose **Universal** or **VALORANT**. This selector appears on each fresh launch.

| Mode | Controls |
| --- | --- |
| Universal | Crosshair shapes, colors, size, thickness, gap, opacity, display, offsets, themes, codes and shortcuts. |
| VALORANT | All crosshair controls, plus the visual spray guide and color filter. |

The settings sidebar ends with **Change mode**, **Quit**, then **@kauie / GitHub**. Change mode returns to the selector and stops the filter and guide. Both are disabled at launch. The crosshair uses your saved visibility setting.

**Hide to tray** keeps the app running. Double-click the tray icon to reopen settings, or right-click it for controls and Quit. The window's close button also quits the app.

## Interface

The mode selector credits @kauie and offers two choices. A sidebar keeps the settings pages in a fixed place, with mode switching and Quit together at the bottom and the GitHub credit beneath them. The crosshair has an actual-size preview; filter colors and tuning sit beside activation and capture settings. Slider values align on the right. Light, Dark and System appearance are available under Crosshair or Shortcuts.

The interface uses native Windows controls with a shared palette, visible keyboard focus and DPI-aware text and spacing. Smaller work areas get scrollbars, and keyboard navigation brings controls into view. The render worker and its capture pacing are unchanged. There are no new dependencies or UI animations. **UI-DESIGN.md** records the supplied Sajid references and the design choices used here.

## Color filter

Use SDR and windowed fullscreen. Select the same **In-game outline** color you use in VALORANT: Purple, Yellow or Red. **Show as** changes the displayed color; Custom accepts six hex digits such as `#9DFF00`.

The background becomes grayscale. Background brightness, outline brightness, contrast and color matching have separate controls. **Boost outlines** strengthens faint matching pixels while retaining the thin outline. Matching affects every pixel with that color, including matching scenery and HUD elements.

**Recommended tuning** applies these static values to the selected source color:

| Setting | Value |
| --- | --- |
| Background | -5 |
| Outline brightness | +10 |
| Contrast | +5 |
| Color matching | 32 for Purple; 22 for Yellow or Red |

Low delay, Boost outlines and Screen proof default to on. The frame rate defaults to Auto. Imported preferences take precedence, including your chosen brightness and frame limit. Recommended tuning keeps your output color and capture preferences.

Opening Kausshair's settings or dialogs pauses the full-screen filter. Minimize the settings or return to the game to see the filter again. This keeps the controls accessible even with **VALORANT only** unchecked.

## Streaming and Screen proof

- **On:** hide the overlays from supported screen captures.
- **Off:** include the filtered output when you share the whole display.

Capturing the original game window directly can omit a desktop overlay. Use a whole-display source in your streaming or sharing app. Stream-visible filtering runs while VALORANT is in front; this prevents the filter from capturing its own output.

The stream-visible path requests unrestricted Windows capture updates when the system supports that interface. The optional self-check compares the system default and unrestricted capture using an app-owned source. Its numeric report does not measure physical mouse-to-display delay or establish live-game compatibility.

## Spray guide

Choose a weapon and enable the guide. Hold the left mouse button to show the estimated spray marker. Select the crouch key and Hold or Toggle behavior. Ares and Odin profiles use ADS; the others use normal fire.

The guide uses the existing Kausshair profiles and manual weapon selection. It draws a visual estimate and does not move the mouse. It pauses outside VALORANT and starts off on each launch. Universal mode leaves the guide's input handling and shortcuts inactive.

## Shortcuts

| Action | Default |
| --- | --- |
| Show or hide crosshair | Ctrl + Shift + C |
| Toggle spray guide | Ctrl + Shift + R |
| Next / previous weapon | Ctrl + Shift + G / F |
| Toggle color filter | Ctrl + Alt + F8 |
| Emergency off and show settings | Ctrl + Alt + F9 |

Imported shortcuts remain in place, including Page Up and Page Down. Crosshair and guide shortcuts can be changed under **Shortcuts**. The filter shortcuts are fixed; emergency off remains reserved. If a shortcut is busy, close the older overlay app and use **Apply shortcuts** to retry.

## Saved settings

The first launch imports `%LOCALAPPDATA%\Kausshair\settings.bin`, falling back to the older Centerline location. An optional `legacy-filter.json` beside the executable imports Outline Lab filter preferences. Both originals remain intact.

Rust preferences save to `%LOCALAPPDATA%\Kausshair\settings-rust.json`. Later launches load that file, so editing the new app does not repeatedly restore old values. **Shortcuts → Import saved settings** accepts a legacy `.bin`, Outline Lab `.json`, or Rust settings file.

Numeric performance reports save beside the Rust settings as `performance-stream.txt` or `performance-screen-proof.txt` after filtering stops. They contain timing and configuration data, without screenshots or recorded input contents. Signed capture-clock differences are diagnostic values, not a measure of mouse latency.

## Build and check

The app targets 64-bit Windows 10 version 2004 or later and Windows 11, with a Direct3D 11 GPU. The unrestricted capture interface is optional; older Windows versions can retain their system capture cadence. Color grading currently supports SDR.

Install Rust and its Windows build tools. For `x86_64-pc-windows-msvc`, use the Visual Studio C++ build tools and Windows SDK. For `x86_64-pc-windows-gnu`, put MinGW binutils, including `as`, `dlltool` and `windres`, on PATH.

```powershell
cargo test --locked
cargo clippy --all-targets --locked -- -D warnings
cargo build --release --locked
```

Or use `build.ps1 -Test`, which runs the tests and Clippy before copying the optimized executable to **build\Kausshair.exe**. The release executable needs no Rust SDK or .NET runtime. The original C files and their `build.cmd` / `test.cmd` remain for reference; use the Rust commands or `build.ps1` for the current app.

The optional self-check renders generated pixels and captures an app-owned window wholly outside the displays. Its UI fixtures also stay off-screen without activation or taskbar buttons.

```powershell
Start-Process .\build\Kausshair.exe -ArgumentList '--self-test --report verification.txt' -WindowStyle Hidden -Wait
```

This check does not capture the desktop or game. Keep live-game testing under your control.

## Source and notices

The application source is MIT licensed; see **LICENSE**. The upstream icon is excluded from that source license, as stated by the original project. Dependency notices are included under **licenses** and **THIRD-PARTY-NOTICES.md**. See **UPSTREAM.md** for the reference revision and migration notes.
