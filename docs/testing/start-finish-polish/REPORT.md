# Grid revs and finish celebrations

During the countdown the existing Engine Simulator bike voices now use the
stationary grid RPM. The player's throttle drives their own bike. Rivals rev
at staggered intervals through their spatial voices.

The start uses two painted bars and a roadside flagger who drops the checkered
flag when the race begins. The finish uses a red overhead banner with checkered
ends and a matching pavement stripe. The decorations leave the race timing and
road clearance intact. The flagger reference is the
[Electronic Arts Road Rash manual](https://www.gamesdatabase.org/Media/SYSTEM/Sony_Playstation/Manual/formated/Road_Rash_-_1995_-_Electronic_Arts.pdf).
The overhead banner reference is an
[archived Mega Drive gameplay capture](https://www.pixel-maniac.com/article/ROAD-RASH-Course-de-Combat-sur-Megadrive/).
The geometry and lettering are authored in the game.

The first three official finishers pump their left fist once, with the right
hand on the throttle when mounted. Crossings within one physics tick are
ordered by their interpolated crossing fraction, with grid slot breaking ties.
Online clients derive podium eligibility from the replicated finish times.

The grid rev envelope, podium eligibility and fist-pump pose tests passed. The
workspace run reported 554 game tests passing, one ignored and the same two
pre-existing failures observed before this change: the high-speed wall-impact
bound and Metropolis standalone static chunk contact equivalence. The content
and core suites passed. Development and release builds, strict Clippy, format,
and the roadmap and source audit checks passed.

The native Hills release smoke passed city, town and hill traversal, crash
recovery and the results fixture. It confirmed spatial bike playback and the
music loop at 0.32 gain. The full-race visual review of the podium gesture and
course art remains open.
