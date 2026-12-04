# Reproducible presentation budgets — P01-007

`ROADDASH_QUALITY` selects an explicit `low`, `medium` or `high` preset.
High remains the default and retains previous rendering defaults. Invalid values
warn and retain high. The immutable budget resource is printed at launch.

| Preset | MSAA | Shadow map | Shadow distance cap | Cloud ray steps |
| --- | ---: | ---: | ---: | ---: |
| low | off | 512 | 150 m | 0 (existing baked fallback) |
| medium | 2 | 1024 | 300 m | 6 |
| high | 4 | 2048 | existing per-course distance | 12 |

The existing explicit cloud, legacy-cloud and shadow diagnostic overrides retain
precedence. No material or facade appearance is altered, so the distant atlas
continues to match the source materials. Camera-add observation also covers
later/replacement cameras. Authoritative bodies, collision, resident populations,
fixed timing, AI, controls, saves and ragdolls do not depend on the preset.

Two preset/camera tests and the shadow-cap/override test pass in the source-built
application. [Preset tests](logs/quality-tests.txt),
[shadow policy](logs/world-tests-quality_caps.txt). Native lower-preset receipts
belong to the final integration matrix. This defines reproducible controls;
it makes no FPS, memory, broad-hardware or visual-approval claim. RFU-PERF-05,
RFU-SKY-04 and display/accessibility requirements retain their wider gates.

No asset, dependency version, task ID or physics tuning is introduced.
