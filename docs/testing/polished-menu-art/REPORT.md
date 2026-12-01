# Polished menu artwork and foliage motion

ADR219 promotes fourteen resized runtime images from the early polished 3D
direction. Thirteen use archived RoadDash draft art and one uses the newly
generated Hills illustration. It provides the Hills track card and backdrop
when Hills is selected. Results select artwork for a win, podium, lower
finish, arrest or wipeout. The archived advancement illustration remains
available pending a career progression screen.

The UI shader samples the original backdrop once with a small animated UV offset
within a soft foliage region per scene. The road, sky and UI sit independently
of the animated region. Flat artwork uses the ordinary UI image node. The
Motion and Anti-Nausea settings also use the static image node when requested.
Opt into the earlier camera tour with `ROADDASH_MENU_FLYOVER=1` or optional
local retail references with `ROADDASH_UI_REFERENCES=/path/to/reference-kit`.

## Hills image source

Built-in image generation used the archived polished splash image as a style
reference. The generated output was resized and cropped to 1280×720 for
`assets/ui/polished/hills.png`.

> Generate a new 16:9 widescreen level-select background image for RoadDash's Hills map. The supplied image is an art-style reference only. Match its polished stylized 3D game key-art rendering, bright nuanced daylight, tactile materials, saturated but natural greens, simple readable shapes and soft atmospheric perspective. Subject: a two-lane asphalt road winding from the foreground through lush rolling green hills, with clustered pines and broadleaf trees and a distinct broad flat-topped plateau across the distant horizon. The plateau should be clearly readable as a landform with steep flanks, softened by blue distance haze. Consider the visual scale of a track-select thumbnail. Show open sky with a few soft clouds, and some foliage near the upper left edge to give the game a place to apply subtle wind animation. Preserve clear separation between the road and hillside. Landscape only, game environment, no rider, no vehicles, no typography, no logos, no framing, no UI, no white spaces or borders.

## Native checks

The Hills release walkthrough completed 22 stages, opened all 16 dossiers,
and covered five viewports from 1280×720 through 3840×2160, including
3440×1440. The course picker and results screen showed the new artwork with
the live controls visible.

Two native 1440×900 splash captures one second apart differed inside the
upper-left foliage, with a difference bounding box of (0, 0)–(317, 184).
A separate control region outside the foliage was pixel-identical.
