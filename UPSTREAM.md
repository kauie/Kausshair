# Upstream

Reference: [kauie/Kausshair](https://github.com/kauie/Kausshair/tree/5d7316fd8701967b52b0e9ab786ec7dd551d914a), commit `5d7316fd8701967b52b0e9ab786ec7dd551d914a`.

The Rust application preserves the five crosshair shapes, appearance controls, KAU1 codes, monitor offsets, themes, tray controls, shortcuts and visual spray profiles. KAU1 colors retain the original Windows COLORREF byte order. The legacy binary settings importer accepts the six historical record sizes from the reference source and preserves extended-key shortcuts.

The source copyright and MIT permission notice are retained in LICENSE. The original repository excludes app.ico from that code license; the provided icon remains a separate asset.

The color shader and capture behavior originated in the user's Outline Lab application. The Rust port adds explicit unrestricted window-capture updates, immediate pool-frame release, native frame pacing, settings focus suspension and separate Universal/VALORANT modes. Crosshairs and spray markers are composited after grading when the filter is active.

No game-memory access, mouse movement or automatic weapon detection is added.
