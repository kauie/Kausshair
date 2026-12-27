<h1 align="center"><img src="docs/kausshair-mark.png" width="34" alt=""> Kausshair</h1>

<p align="center">A free, open-source crosshair overlay for Windows. Pick a shape or paste a friend’s code.</p>

<p align="center">
  <a href="https://github.com/kauie/Kausshair/releases/latest"><img src="https://img.shields.io/github/v/release/kauie/Kausshair?color=bea4ff&amp;labelColor=292240" alt="Latest release"></a>
  <a href="https://github.com/kauie/Kausshair/releases"><img src="https://img.shields.io/github/downloads/kauie/Kausshair/total?color=f5a9c5&amp;labelColor=292240" alt="Total downloads"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-ffdfb2?labelColor=292240" alt="MIT license"></a>
</p>

<p align="center"><img src="docs/stillwater.png" width="800" alt="A white crosshair centered over a moonlit lake between violet mountain ridges"></p>

<p align="center">
  <strong><a href="https://github.com/kauie/Kausshair/releases/latest/download/Kausshair.exe">Download Kausshair.exe</a></strong> ·
  <a href="#try-a-crosshair">Try a crosshair</a> ·
  <a href="#controls">Controls</a> ·
  <a href="https://github.com/kauie/Kausshair/issues">Report a bug</a>
</p>

## Get started

1. Download and open [Kausshair.exe](https://github.com/kauie/Kausshair/releases/latest/download/Kausshair.exe) on 64-bit Windows 10 (version 1703 or later) or Windows 11. Everything you need is in that one file.
2. Pick a shape, color, and size. The crosshair starts at the exact center of your primary display. Clicks pass through to your game.
3. Select **Hide to tray** to keep the overlay running. Press <kbd>Ctrl</kbd> + <kbd>Shift</kbd> + <kbd>C</kbd> to hide or show the crosshair while you play.

Use **borderless** or **windowed** mode. Exclusive fullscreen can hide desktop overlays. Each game or tournament sets its own rules for third-party crosshairs.

## Try a crosshair

Copy a code below, choose **Import crosshair**, and paste it. Check the preview before you click **Apply**. The pictures are enlarged so you can see the gaps and outlines.

| Preview | Style | Import code |
| :---: | --- | --- |
| <img src="docs/cross.png" width="52" alt="White cross with an open center"> | Moonlight · Cross | `KAU1-001002066401-FFFFFF321524` |
| <img src="docs/x.png" width="52" alt="Light blue diagonal cross"> | Frost · X | `KAU1-011602066401-FFBFA8181220` |
| <img src="docs/circle.png" width="52" alt="Lavender ring with a center dot"> | Orbit · Circle | `KAU1-021202006403-FFA4BE261518` |
| <img src="docs/dot.png" width="52" alt="Small mint green dot"> | Mint · Dot | `KAU1-030602006401-AEFF81181220` |
| <img src="docs/t.png" width="52" alt="Amber T with an open top"> | Dusk · T | `KAU1-041602046401-88CAFF181220` |

To share your own design, select **Export crosshair** and send the copied code to a friend. They get your crosshair style and keep their own monitor, offsets, shortcut, and theme.

## Controls

| What you want to do | Where to find it |
| --- | --- |
| Reopen settings | Double-click the Kausshair icon in the Windows system tray. |
| Add a center dot | Turn on **Center dot** for Cross, X, Circle, or T. For Dot, adjust **Size**. |
| Make the crosshair easier to see | Open **Advanced** to adjust thickness, gap, opacity, and outline color. Check the preview on both backgrounds. |
| Center it on another monitor | Under **Advanced**, choose a display and set both offsets to `0`. |
| Change the shortcut | Click **Advanced → Toggle key** and press your preferred key combination. |
| Use the Stinger guide | Turn on **Stinger guide**, or press <kbd>Ctrl</kbd> + <kbd>Shift</kbd> + <kbd>R</kbd>. Hold the left mouse button to show the moving marker. |
| Change the guide shortcut | Under **Advanced**, change **Guide key**. The guide starts off each time you open Kausshair. |
| Change the settings window theme | Choose **System**, **Light**, or **Dark**. |

The Stinger guide responds to mouse input anywhere on your desktop while it is
enabled. Its marker hides when you release the button, and its estimate settles
gradually between quick bursts. It rises above the crosshair according to the
estimated firing pattern and stays anchored there when you move the mouse.
Switch it off when using another weapon. The guide uses an approximate profile
and does not read the game or move the mouse; see [the profile notes](docs/stinger-profile.md)
for its limitations. Its behavior with individual games and anti-cheat systems
has not been verified.

<details>
<summary>Updating and saved settings</summary>

Kausshair saves changes automatically in `%LOCALAPPDATA%\Kausshair\settings.bin`. To update, choose **Quit** from the tray menu, replace the old EXE with the [latest release](https://github.com/kauie/Kausshair/releases/latest), and open it again.

</details>

<details>
<summary>Build from source</summary>

On Windows, add Zig 0.13.0 to your PATH or open an x64 MinGW-w64 command prompt with `windres` and `gcc`. Run this command from the repository root.

```cmd
build.cmd
```

The build creates `build\Kausshair.exe`.

Run `test.cmd` from the same command prompt to check the recoil model, saved
settings compatibility, crosshair codes, and Windows raw-input registration.

</details>

Made by [@kauie](https://github.com/kauie) · [MIT license](LICENSE) for the source code. The bundled icon is outside the code license.
