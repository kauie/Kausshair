# Kausshair

<p align="center"><img src="docs/kausshair-mark.png" width="104" height="104" alt="Kausshair mark with a pale K and lavender center dot"></p>

<p align="center">Free, open-source crosshair overlay for Windows.</p>

<p align="center"><a href="https://github.com/kauie/Kausshair/releases/latest/download/Kausshair.exe"><strong>Download Kausshair.exe</strong></a> · <a href="https://github.com/kauie/Kausshair/releases/latest">Release notes</a> · <a href="LICENSE">MIT license</a></p>

Open the downloaded EXE on 64-bit Windows 10 (version 1703 or later) or Windows 11. The app runs from that one file.

## Set up your crosshair

| Shape | Cross (+) | X | Circle | Dot | T |
| :--- | :---: | :---: | :---: | :---: | :---: |
| Preview | **+** | **×** | **○** | **●** | **T** |

1. Pick a shape, color, and size. The preview shows your crosshair on both light and dark backgrounds.
2. Select **Hide to tray** to keep the overlay running. It starts centered on your primary monitor and lets clicks pass through.
3. Use **Ctrl+Shift+C** to toggle the overlay. Double-click the tray icon to reopen settings.

Turn on **Center dot** to add a dot to Cross, X, Circle, or T. Open **Advanced** to adjust thickness, gap, opacity, outline, monitor, offsets, or the toggle hotkey. Choose **System**, **Light**, or **Dark** for the settings window. Kausshair saves your settings automatically.

## Share a crosshair

Select **Export crosshair** to copy a code. A friend can paste it into **Import crosshair**, preview the crosshair, and choose **Apply**. The code contains appearance settings only.

## Game compatibility

Use borderless or windowed mode. True exclusive fullscreen can hide desktop overlays. Check the rules for your game or tournament before using a third-party overlay.

## Build from source

On Windows, put Zig 0.13.0 on PATH or open an x64 MinGW-w64 command prompt with `windres` and `gcc`. From the repository root, run:

```cmd
build.cmd
```

The executable appears at `build\Kausshair.exe`.

Made by [kauie](https://github.com/kauie). The [MIT license](LICENSE) covers the program source. The bundled app icon is outside the code license.
