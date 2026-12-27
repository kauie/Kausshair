<h1 align="center"><img src="docs/kausshair-mark.png" width="34" alt=""> Kausshair</h1>

<p align="center">A free, open-source Windows crosshair overlay for games. Pick a shape or import a code.</p>

<p align="center">
  <a href="https://github.com/kauie/Kausshair/releases/latest"><img src="https://img.shields.io/github/v/release/kauie/Kausshair?color=bea4ff&amp;labelColor=292240" alt="Latest release"></a>
  <a href="https://github.com/kauie/Kausshair/releases"><img src="https://img.shields.io/github/downloads/kauie/Kausshair/total?color=f5a9c5&amp;labelColor=292240" alt="Total downloads"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-ffdfb2?labelColor=292240" alt="MIT license"></a>
</p>

> [!CAUTION]
> **Use at your own risk.** Overlays and spray guides may break game or tournament rules and lead to account penalties. Anti-cheat compatibility is unverified. Check your game's rules; if unsure, don't use it. Riot's [VALORANT developer policy](https://developer.riotgames.com/docs/valorant) lists certain real-time performance guides as unapproved.

<p align="center"><img src="docs/stillwater.png" width="800" alt="A white crosshair centered over a moonlit lake between violet mountain ridges"></p>

<p align="center">
  <strong><a href="https://github.com/kauie/Kausshair/releases/latest/download/Kausshair.exe">Download Kausshair.exe</a></strong> ·
  <a href="#try-a-crosshair">Try a crosshair</a> ·
  <a href="#controls">Controls</a> ·
  <a href="https://github.com/kauie/Kausshair/issues">Report a bug</a>
</p>

## Get started

1. Download and open [Kausshair.exe](https://github.com/kauie/Kausshair/releases/latest/download/Kausshair.exe) on 64-bit Windows 10 (version 1703 or later) or Windows 11.
2. Pick a shape, color, and size. The crosshair appears at the center of your primary display, and clicks pass through it.
3. Select **Hide to tray** to keep the overlay running. Press <kbd>Ctrl</kbd> + <kbd>Shift</kbd> + <kbd>C</kbd> to show or hide it.

Use **borderless** or **windowed** mode; exclusive fullscreen can hide desktop overlays.

## Try a crosshair

Copy a code, choose **Import crosshair**, and check the preview before clicking **Apply**. Images are enlarged to show gaps and outlines.

| Preview | Style | Import code |
| :---: | --- | --- |
| <img src="docs/cross.png" width="52" alt="White cross with an open center"> | Moonlight · Cross | `KAU1-001002066401-FFFFFF321524` |
| <img src="docs/x.png" width="52" alt="Light blue diagonal cross"> | Frost · X | `KAU1-011602066401-FFBFA8181220` |
| <img src="docs/circle.png" width="52" alt="Lavender ring with a center dot"> | Orbit · Circle | `KAU1-021202006403-FFA4BE261518` |
| <img src="docs/dot.png" width="52" alt="Small mint green dot"> | Mint · Dot | `KAU1-030602006401-AEFF81181220` |
| <img src="docs/t.png" width="52" alt="Amber T with an open top"> | Dusk · T | `KAU1-041602046401-88CAFF181220` |

To share a design, select **Export crosshair** and send the code. The recipient keeps their own monitor, offsets, shortcut, and theme.

## Controls

The shortcuts below are defaults. You can change them under **Advanced**.

| Action | Control |
| --- | --- |
| Reopen settings | Double-click the Kausshair system tray icon. |
| Add a center dot | Turn on **Center dot** for Cross, X, Circle, or T. For Dot, adjust **Size**. |
| Adjust visibility | Under **Advanced**, change thickness, gap, opacity, and outline color. Check the preview on both backgrounds. |
| Center on another monitor | Under **Advanced**, choose a display and set both offsets to `0`. |
| Change the crosshair shortcut | Select **Advanced → Toggle key** and press a key combination. |
| Use a spray guide | Turn on **Spray guide** or press <kbd>Ctrl</kbd> + <kbd>Shift</kbd> + <kbd>R</kbd>. Choose a gun and hold the left mouse button to show the marker. |
| Switch guns | Press <kbd>Ctrl</kbd> + <kbd>Shift</kbd> + <kbd>G</kbd> for next or <kbd>Ctrl</kbd> + <kbd>Shift</kbd> + <kbd>F</kbd> for previous. The gun name appears briefly. Change shortcuts under **Advanced → Next gun / Prev gun**. |
| Switch to the crouching profile | Hold <kbd>Left Shift</kbd>. Change the key or choose **Hold** or **Toggle** under **Advanced**. |
| Change the guide shortcut | Change **Guide key** under **Advanced**. The guide starts off each time you open Kausshair. |
| Change the settings theme | Choose **System**, **Light**, or **Dark**. |

The optional spray guide has VALORANT profiles for **Stinger, Ares, Odin, Spectre,
Phantom, Vandal, and Frenzy**, with standing and crouching versions. Ares and Odin
use aiming down sights (ADS); the others use normal fire. Select the gun yourself:
Kausshair doesn't detect the weapon or ADS.

When enabled, the guide responds to mouse input anywhere on your desktop. The
marker shows an estimated spray path around the crosshair, hides on release, and
recovers gradually between bursts. Profiles are rough averages from VALORANT
recordings; they don't track impacts or guarantee shot placement. Kausshair doesn't
read the game, confirm shots, or move the mouse. See the [weapon profile notes](docs/weapon-profiles.md)
and [Stinger notes](docs/stinger-profile.md) for details and limitations.

<details>
<summary>Updating and saved settings</summary>

Settings save automatically in `%LOCALAPPDATA%\Kausshair\settings.bin`. To update, choose **Quit** from the tray menu, replace the EXE with the [latest release](https://github.com/kauie/Kausshair/releases/latest), and reopen it.

</details>

<details>
<summary>Build from source</summary>

On Windows, add Zig 0.13.0 to your PATH or open an x64 MinGW-w64 command prompt with `windres` and `gcc`. From the repository root, run:

```cmd
build.cmd
```

The build creates `build\Kausshair.exe`.

Run `test.cmd` from the same command prompt to check the recoil model, settings
compatibility, crosshair codes, shortcuts, and Windows raw-input registration.

</details>

Made by [@kauie](https://github.com/kauie) · [MIT license](LICENSE) for the source code. The bundled icon is outside the code license.
