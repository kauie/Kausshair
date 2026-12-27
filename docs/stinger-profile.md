# Stinger profile notes

## Crouched profile

The crouched profile uses a third 1920×1080, 60 FPS practice-range recording.
The player reported crouching throughout. Eight Stinger sprays, with the target
cleared between them, were sampled at approximately 0.1-second intervals.
Their starts were approximately 15.12, 21.48, 27.23, 33.13, 38.67, 43.82,
49.53 and 56.18 seconds into the recording. As with the standing profile,
the board was aligned between frames and newly visible yellow impact pixels
were grouped and averaged; obvious outliers and overlapping marks limit
the precision of the result.

At 0.6 seconds the sampled mean was about 7 pixels right and 27 pixels above
the crosshair; at 0.7 seconds it was 5 pixels right and 47 pixels above.
Later samples varied around 43–50 pixels above. The smoothed guide stays at
the crosshair vertically for the first 0.4 seconds, then follows these
approximate positions. This avoids showing the brief downward displacement in
some early samples and matches the standing guide's presentation.

The crouch key tracks keyboard input, not the character's actual stance.
Toggle mode can get out of sync with the game; disabling and re-enabling the
guide resets it to standing.

## Standing profile

The built-in profile is a rough guide to unscoped Stinger fire, based on the
two 1920×1080, 60 FPS practice-range recordings supplied for this change. The
player reported keeping the mouse still in the first recording. The second was
requested under the same conditions, with the target cleared between sprays.

The target board was aligned between frames to identify newly visible marks.
Their positions were then measured relative to the screen-center crosshair,
including the camera movement visible in the recordings. Six sprays from the
second recording were sampled at roughly 0.1-second intervals. Newly visible
yellow impact pixels were grouped; obvious outliers were excluded and their
centers were averaged across the sprays. The smoothed guide ends roughly 60
pixels above and 17 pixels left of the crosshair at 1080p, then scales with the
selected display's height.

Some marks overlap or are obscured by firing effects, and a sample may include
multiple shots. The guide is an approximate average of visible marks, not an
exact shot-by-shot reconstruction or a guarantee of live accuracy.

The table shows a few sampled averages before smoothing. Coordinates are in
pixels relative to the screen-center crosshair at 1080p; negative values are
left or up. Start times and the count of usable spray samples are approximate.

| Time held | Average X | Average Y | Samples |
| --- | ---: | ---: | ---: |
| 0.2 s | -1 | 13 | 3 |
| 0.4 s | -1 | -7 | 3 |
| 0.6 s | 10 | -44 | 3 |
| 0.8 s | 1 | -53 | 3 |
| 1.0 s | -1 | -61 | 4 |
| 1.2 s | -17 | -66 | 4 |

The marker represents an estimated spray position relative to the crosshair.
It moves with firing time; mouse movement does not change its position relative
to the crosshair. Sensitivity, field of view, zoom, and display settings can
change how the marker relates to the game. The
overlay does not read the game, see impacts, detect the equipped weapon, or
know whether a shot fired. It therefore cannot promise accurate compensation,
especially while aiming at a moving target or firing while moving.
