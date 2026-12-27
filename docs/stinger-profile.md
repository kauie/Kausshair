# Stinger profile notes

The built-in profile is a rough guide to unscoped Stinger fire, based on the
two 1920×1080, 60 FPS practice-range recordings supplied for this change. The
player reported keeping the mouse still in the first recording. The second was
requested under the same conditions, with the target cleared between sprays.

The target board was aligned between frames to reduce camera-motion effects.
In the second recording, the uppermost visible impact marks after several
sprays were roughly 114–142 pixels above the starting point at 1080p. Their
centers and the timing of individual impacts are uncertain because marks can
overlap and firing effects obscure them. The initial curve rises toward about
135 pixels, and is scaled by the selected display's height. It is a smoothed
starting approximation, not a shot-by-shot reconstruction. Horizontal spread
varied, so the profile does not predict a horizontal recoil pattern.

The marker represents estimated deviation from the starting aim. It rises as
the estimate builds, and pulling the mouse down moves it toward the center.
Mouse movement uses an adjustable scale. Mouse counts are not game aim
coordinates: sensitivity, field of view,
zoom, and display settings can change how the marker relates to the game. The
overlay does not read the game, see impacts, detect the equipped weapon, or
know whether a shot fired. It therefore cannot promise accurate compensation,
especially while aiming at a moving target or firing while moving.
