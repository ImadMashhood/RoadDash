# Published Source08 CI

All ten jobs in [PR run48669863167](https://github.com/ImadMashhood/RoadDash/actions/runs/48669863167)
for commit6e79601c64b8f088b98b856b926917f593312929 completed successfully.
This includes both complete Linux/Windows checks and all eight feature jobs.
[Original job/step summaries](RUN.json) retain skipped platform steps.

Both platforms pass847 application tests,814 offline application tests,
270 core tests and74 content tests. Five application and two core tests remain
ignored; CLI/doc/pure/lab/benchmark commands have their own summaries. The camera
cadence test passes in default and offline configurations on both platforms.
The seven portable racer-validator protocol tests also pass on Windows.
Formatting, strict workspace/all-target Clippy, builds and the remaining audit/
roadmap/protocol steps pass. This establishes software CI coverage, not physical
Windows input/audio/gamepad, GPU performance or human acceptance.

[Linux log](linux.log.gz), [Windows log](windows.log.gz) and
[decoded-text hashes/excerpts](LOGS.json) preserve the tool-decoded UTF8 text.
The transport ZIP bytes were not supplied and are not claimed as hashed.
Earlier f347 camera/process-fixture failures remain preserved; this run verifies
the Source08 corrections without relaxing their original gates.

The separate push run48669843942 was still running its Windows offline suite at
the last observation; nine jobs had succeeded and none had failed. Its unfinished
state is separate from this completed ten-job PR run. Native City-default
recovery, Hills census,100FPS/full-route and all unwaived Epic gates remain open.
