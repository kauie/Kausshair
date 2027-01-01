# Kausshair 0.6.1 interface

Kausshair uses a native Windows interface. The capture worker, static filter shader and input timing run separately from the settings window.

The typography, spacing and grouping below draw on these references.

- Typography: https://www.youtube.com/watch?v=9-oefwZ6Z74
- Spacing: https://www.youtube.com/watch?v=-O1ds-kPUZg
- Grouping: https://iamsajid.com/ui-cards/
- Readable spacing transcript: https://sozai.app/transcript/easy-way-pick-perfect-spacing/

## Visual system

Six dark palette values: Canvas #191B1F, Surface #24272D, Border #6A7482, Text #F1F3F5, Secondary #ADB4BF, Accent #ABC4F6. Light mode uses the corresponding restrained neutral palette. Accent marks selected navigation, active controls and the main action.

Segoe UI keeps the utility consistent with Windows without loading font files. Body text is 15 logical pixels; captions 13; emphasized controls 16 semibold; the wordmark 20 semibold; page titles 28 semibold. Windows DPI scaling applies to the layout and text. Smaller work areas get native scrollbars; keyboard navigation brings controls into view.

Settings align left. Labels sit close to their controls; larger gaps separate tasks. Values align at a common right edge. Corners use an 8-pixel diameter, with no animated decoration.

```text
Mode selector
+----------------------------------------------------+
| Kausshair                         @kauie / GitHub   |
|                                                    |
| Choose a mode                                      |
| Pick the tools you want to use.                     |
| [ Universal             ] [ VALORANT             ] |
| [ Crosshair tools       ] [ Crosshair + game tools] |
+----------------------------------------------------+

Settings
+------------+---------------------------------------+
| Kausshair  | Page title                            |
| Mode       | Short description                     |
|            |                                       |
|            | Main adjustments    Preview / action  |
| Crosshair  | Label          value                  |
| Color filter| -----------------   Display          |
| Spray guide| Related controls    Placement         |
| Shortcuts  |                                       |
|            |                                       |
| Change mode|                                       |
| Quit       | Hide to tray       Emergency shortcut |
| @kauie     | Status                                |
+------------+---------------------------------------+
```

The crosshair gets a larger actual-size preview. The filter puts color and tuning on the left, activation and capture controls on the right. Shortcuts use rows, so actions and bindings are easy to compare. Screen proof explains whether the overlay is hidden from captures.

Native checkbox, combo and trackbar behavior preserves keyboard input while their painting follows the shared palette. The interface adds no framework or continuous animation.

The settings sidebar ends with Change mode, Quit, then the @kauie / GitHub credit. This order is shared by both modes and follows keyboard traversal order within the sidebar. The opening selector keeps its GitHub credit in the header.
