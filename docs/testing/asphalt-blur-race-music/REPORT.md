# Asphalt Blur race music

The supplied `Asphalt_Blur_Instrumental_RoFormer.wav` is a 2:25 stereo,
44.1 kHz recording. The local playtest reads the unmodified file from
`local-media/Asphalt_Blur_Instrumental_RoFormer.wav` in the checkout.
The recording is local playtest media with redistribution rights unverified.

Playback begins at the countdown and loops through the race. Pausing preserves
the playhead and results end playback. The music starts at 32% linear gain
(about −10 dB), then follows the existing master volume and mute.

The native Hills render smoke confirmed an advancing Bevy sink in loop mode at
0.32 gain. The lifecycle test checks that the same loop remains active through
countdown, racing and pause, and stops at results.
