# Jump scope audit — unchanged full-case failures

Both actual V2 jump cases remain whole15-second FAIL with original validation
error `required physical event absent`. No source, gate, timing or verdict is
changed by this audit. Both natural native exits are1; matrix has no received
signals. Other four turn/impact cases pass their functional controls.

| Recorded fact | Jump120 softwareHz | Jump144 softwareHz |
| --- | ---: | ---: |
| Actual apex global tick |93|82|
| First landing global tick / active tick |129/75|118/75|
| Captured active-tick span,480 real PNGs |0–239|0–200|
| First later Falling global tick / active tick |349/295|338/295|
| Capture complete / drops |true/0|true/0|
| Full camera rows |1802|2161|
| Moving zero/one-tick cohorts |887/886|1240/886|
| Prior independent focus-anchor max error,m |0.000150030|0.000150916|
| Final stage at active900 |Riding|Riding|
| Whole15-second case |FAIL|FAIL|

The first landing is latched at active75 (1.25 simulated seconds), after observed
rising/airborne motion and with both wheels supported, RecoveryStage::Riding.
The prescribed15 active ticks of lead and30 of tail are contained in both actual
frame sequences. No crash is observed in either captured interval; the first
Falling sample occurs later at active295 (~4.9167s), outside both PNG windows.
The two cadences record the same later sample: progress1286.69384765625m,
lane−2.0261383056640625m, position[-562.78991699,5.10390377,1148.36706543].
This demonstrates that recorded later sample repeats; it is not a claim of
bitwise equality of the full simulation or a diagnosed collision cause.

At landing, the event was valid and latched. The final case qualification also
requires no crash during the entire15seconds; sticky crash_observed becomes true
at295, so the unchanged final qualification fails. The error string is therefore
broader than the raw observation: the physical landing is PRESENT, but its
whole-case no-later-crash qualification fails. Ending Riding does not erase the
intervening crash. Do not relabel either whole-case result as a pass, shorten its
window, or retroactively change its declared event/gates.

The existing numerical validator reports no other violations (raw body-bit
preservation, real tick cohorts, actual-producer/final-camera consistency,
independent history/alpha focus and complete frame/readiness evidence). These
are scoped technical observations, not a human no-jitter/readability verdict or
physical120/144Hz verification. All480 frames are reviewable at index.html;
playback is explicitly24fps slow inspection. Full later camera/body pose rows
remain in original camera.json, but later-crash PNGs were not captured.

Exact later crash cause/other-actor identity is UNKNOWN. The fixture collision
observer records only the optional added impact barrier; jump has no such
barrier. A false actual_fixture_collision flag does not establish no collision.
The existing performance windows have no contact/crash-event/health/outcome
cause fields. Location, steering, abrupt speed reset and body states alone cannot
identify the collider or distinguish every production crash path. No new native
process or cause-chasing replay was performed; no cause is fabricated.

Original raw files and image pins remain untouched. The lightweight viewer reads
only case/execution metadata and checks all2880 PNG file paths/sizes against the
existing validated manifests. It does not copy/read/recompute image pixels, parse
large raw pose tables, generate interpolated frames, run FFmpeg, Cargo or native.
Human readability approval remains absent; P04-004 remains OPEN.
