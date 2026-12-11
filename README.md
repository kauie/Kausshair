# Kausshair

Kausshair is a free, open-source crosshair overlay for Windows. It is designed to work with most games in borderless or windowed mode.

## Download

[Download Kausshair.exe](https://github.com/kauie/Kausshair/releases/latest/download/Kausshair.exe) from the [latest release](https://github.com/kauie/Kausshair/releases/latest). Open the single file to run it. It works on 64-bit Windows 10 (version 1703 or newer) and Windows 11. The icon is built in, and the app needs no installer or companion files.

## Using Kausshair

- **Choose a shape.** Pick Cross, X, Circle, Dot, or T. Adjust the color and size, or add a center dot. The preview shows the result against light and dark backgrounds.
- **Play with the overlay.** It starts at the exact center of the primary display and lets clicks pass through. Select **Hide to tray** to keep it active. Press **Ctrl+Shift+C** to toggle it or double-click the tray icon to reopen settings.
- **Fine-tune and share.** Open **Advanced** for thickness, gap, opacity, outline, monitor, pixel offsets, and the toggle hotkey. **Export crosshair** copies a code that a friend can preview and apply with **Import crosshair**.
- **Pick a theme.** Use System, Light, or Dark. Settings save automatically and load the next time you open the app.

True exclusive fullscreen can prevent desktop overlays from appearing. Individual games and tournaments set their own rules for third-party overlays.

## Build from source

Run build.cmd with Zig 0.13.0 on PATH, or use an x64 MinGW-w64 command prompt with windres and gcc. The script creates build/Kausshair.exe.

The program source is [MIT licensed](LICENSE). The bundled icon is outside the code license.

Made by [kauie](https://github.com/kauie).
