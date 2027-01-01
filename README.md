# Kausshair

A crosshair overlay for Windows. Pick a shape, color and size, or import a crosshair code.

![Kausshair crosshair settings](docs/rust-crosshair.png)

- **Universal:** crosshair tools for any game.
- **VALORANT:** the same tools, plus a color filter and visual spray guide.

## Get started

The Rust version is a preview. The [v1.1.0 download](https://github.com/kauie/Kausshair/releases/tag/v1.1.0) is the older C app.

To build the Rust app, install Rust and the [Windows build tools](docs/usage.md#build-and-check), then run in PowerShell:

```powershell
git clone https://github.com/kauie/Kausshair.git
cd Kausshair
.\build.ps1 -Test
```

Close any older copy, open **build\Kausshair.exe**, and choose a mode. Use borderless or windowed fullscreen.

## Shortcuts

| Action | Default shortcut |
| --- | --- |
| Show or hide crosshair | Ctrl + Shift + C |
| Toggle color filter | Ctrl + Alt + F8 |
| Toggle spray guide | Ctrl + Shift + R |
| Emergency off and open settings | Ctrl + Alt + F9 |

Change bindings under **Shortcuts**. The two filter shortcuts are fixed.

**Hide to tray** keeps the app running. Double-click its tray icon to return. Settings save automatically.

To show the filter on stream, turn off **Screen proof** and share your whole display.

## More help

See the [full guide](docs/usage.md) for filter settings, importing old settings and troubleshooting. The spray guide is a visual estimate; it doesn't move your mouse.

Anti-cheat compatibility is unverified. Check your game's rules before using overlays or spray guides.

Made by [@kauie](https://github.com/kauie). [MIT source license](LICENSE); see [asset and dependency notices](THIRD-PARTY-NOTICES.md).
