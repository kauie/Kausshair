# Weapon guide measurements

The additional guides use the user's 1920×1080, approximately 60 FPS practice
range recordings. Ares and Odin are measured while aimed down sights (ADS);
Spectre, Phantom, Vandal and Frenzy are measured without ADS. Separate recordings supply the
standing and crouching profiles. The user confirmed that the mouse was still
while firing in the Ares recordings. The other recordings were requested under
the same conditions; mouse movement cannot be verified from video alone.

| Weapon and stance | Clip filename suffix | Approximate spray start times (seconds) |
| --- | --- | --- |
| Ares crouching, ADS | `152311882` | 1.8, 13.6, 24.9, 35.7 |
| Ares standing, ADS | `152649001` | 1.9, 13.6, 24.1, 36.5, 46.1, 56.2 |
| Odin crouching, ADS | `152958001` | 1.5, 17.9, 33.7, 46.8, 62.7 |
| Odin standing, ADS | `153138575` | 1.3, 14.8, 27.4 |
| Spectre standing | `153501683` | 1.6, 10.0, 16.7, 24.5, 30.8, 37.6, 44.8 |
| Spectre crouching | `153724833` | 1.7, 11.9, 19.0, 26.0, 33.0, 40.8 |
| Phantom standing | `153856707` | 2.4, 11.0, 19.5, 26.6, 34.0, 41.4 |
| Phantom crouching | `154025410` | 1.5, 10.8, 19.0, 26.4, 34.4, 42.4 |
| Vandal standing | `154323604` | 1.4, 9.3, 16.6, 23.9, 34.3, 42.8 |
| Vandal crouching | `154502823` | 2.5, 10.0, 17.3, 24.6, 32.1, 39.2 |
| Frenzy standing | `154626143` | 1.4, 8.2, 14.6, 20.6, 28.3, 34.1, 40.0, 45.5, 51.5, 56.8, 62.6 |
| Frenzy crouching | `154807459` | 2.4, 8.3, 14.2, 19.9, 26.0, 32.0, 37.7, 43.2, 50.0, 55.4 |

Compact bright impact flashes near the center of the target were sampled at
approximately 20 frames per second. Their screen-space positions were grouped
in quarter-second intervals across sprays, filtered for spatial outliers,
averaged and lightly smoothed. Some intervals contain multiple observations of
the same flash and are not independent shot counts. The yellow ADS reticle,
overlapping impacts, muzzle flashes, target marks, approximate start times,
frame compression and the small number of samples can affect the estimates.
The Odin standing recording has only three sprays and earlier marks remain on
the target during later sprays. These measurements are a starting point for
testing, not a guarantee that live shots will land at the marker.

The guide's dot stays relative to the screen-center overlay and follows elapsed
fire time, not the moving in-game ADS reticle or the player's mouse. It switches
stance based on the configured crouch key. It does not read game state, know
which weapon is equipped, detect ADS or confirm that shots were fired. Select
the matching gun manually; Ares and Odin assume ADS. Estimated spray durations
are 4.0 seconds for Ares, 6.5 for Odin, 2.25 for Spectre, 2.75 for Phantom,
2.5 for Vandal and 1.5 for Frenzy.
