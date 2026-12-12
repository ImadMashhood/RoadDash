# PRIVATE fixed-opening-v2 framing supplement — UNRUN

Scope RFU-HILLS-06: a fixed-camera observation of actual opening traffic at view station500m, at predeclared actual race20s/30s triggers. NOT a successful player-arrival replay. Original player-arrival mode, its failed native5d receipt/images absence, original driver/validator and all vehicle/traffic/physics controls remain unchanged. No actor, route, TrafficId/start, body, input, health, recovery or time write is added. Existing HOLD_W still writes actual VehicleIntent buffer.held and the actual player remains free to leave the road/stop as before; no autopilot, steering, keyboard-edge simulation or teleport.

## Retained first failure

Source5d18/binary frozen root output/testing/epic01-native-source-5d18dc59/output/testing/epic01-completion/traffic-arrival-observers-arrival-hills0 has nativeexit0, stable source/binary fences,600numeric rows, but no player400/550arrival/wait origins/twoPNGs. Player reaches only about4.383m and later stands healthy100 after leaving road. This is invalid arrival framing, not observed car absence. Existing observed cohort near race20.01653s: IDs38..43 stations619.77,439.16,659.77,699.77,509.17,739.77. Near30.01638s:489.77,619.15,529.77,569.77,689.17,609.77. These are recorded sparse samples, not exact future20/30time claims, and do not waive native visual review. Both actual travel directions are present in the raw traces. No old failure is relabeled passed.

## Runtime delta (one existing module only)

Absent ROADDASH_TRAFFIC_ARRIVAL_MODE is exactly original player-arrival targets400/550, original camera behavior and schema. Explicit fixed-opening-v2 enables NEW schema2 and timed targets20/30 ONLY while Racing. An unknown mode fails. The existing primary ChaseCamera Transform is written after game::camera and before camera_occlusion, Hills atmosphere/wildlife camera consumers and TransformSystems::Propagate, only when unparented and without RigidBody/Collider, Camera.is_active=true and its normalized RenderTarget equals the unique actual PrimaryWindow with nonzero dimensions BEFORE any Transform write. The write helper itself repeats the active/target admission, so inactive/wrong-target cases preserve their original Transform. No camera body/scene/actor is spawned. Readiness, one-inflight screenshot/ACK processing and bounded numeric cohort observer are retained.

Camera uses actual track.street_sample route0/centreline at468m plus12m world-up; aims toward actual centreline560m. This is view500 with32m backward/60m forward roadway samples, no lateral12m facade offset. No FOV, player vehicle response or controller change. Native actual geometry/pixels still must prove framing is clear; source arithmetic does not prove absence of buildings. Camera may affect normal camera-dependent streaming/visibility or actor admission; those existing controllers are unchanged, but no identical full-world trajectory claim is made.

Schema2 header/request declares mode fixed-opening-v2, scope NOTplayer-arrival, view_station_m500 and target_race_seconds20/30. It retains actual race elapsed and actual player station/state. It removes legacy threshold_station from timed events; PNGs are traffic-arrival-fixed-opening-20s/30s.png, never400/550arrived. Wait metadata includes actual time overshoot/wait/player station. Requests record same-frame propagated camera/cohort and expected roadway camera, actual-minus-expected translation/rotation, nonphysical/unparented contract. No magic pose epsilon or new clearance gate; nonzero normal presentation deviations are retained for review. ACK remains separate readback metadata, never substituted actor pose. Last-completed-frame readiness is explicitly labeled as before. No phase/car/time selection or automatic retries.

4200renderframes,3600Racing-tick numeric bound/6tickcadence and600second native timeout remain unchanged. Missing readiness/capture/backend/support/finite data remain explicit failures/unknowns; no new all60s zero-contact, human or cost gate. Root still needs actual view_image review to decide whether several visibly supported/spaced cars with both directions are legible. NDC guides and source readiness are not pixel proof. All existing13civilian save/reset/model/support/collision controls remain necessary.

## Executable interface after review/integration/full checks/fresh freeze and window grant

```
python3 /home/imad/Documents/ChatGPT/RoadRash/output/testing/epic01-fixed-opening-supplement-private/run_arrival_v2.py \
 --root /ABS/NEW_FROZEN_CHECKOUT --receipt /ABS/NEW_FROZEN_RECEIPT.json \
 --tag UNIQUE_FIXED_OPENING --mode fixed-opening-v2 --execute
```

No execute prints plan only. Output root/output/testing/epic01-completion/traffic-arrival-v2-TAG is unique. Same owned-session V2 process helpers/source+binary+asset+helper/receipt fences/high-quality sanitized environment/600s native watchdog, no retries. Extra override ONLY ROADDASH_TRAFFIC_ARRIVAL_MODE=fixed-opening-v2. Command remains actual binary --racer-ai-survey/HOLD_W/4200. Driver explicitly records mode/supplement scope. --mode player-arrival-v1 selects unchanged original validator and absent mode override; this does not rerun or overwrite5d.

Independent validator validate_fixed_opening_v2.py directly consumes schema2/timed filenames; it does not transform source data into a fake400/550arrival. It retains every original3600/4200finite/dt/6ID/44sourceguard/backend/support/truncation/capture/readiness/PNG check and requires new timed schema/nonphysical camera/actualtime/overshoot fields. Actual stuck player4.37m can validate fixed-view DATA; literal status explicitly says player-arrival NOTestablished, row_closed=false and pixels_reviewed=false. Original copied validate_player_arrival_v1.py is byte-identical to original private validator. Each validator rejects the other schema; no workaround or retrospective pass.

## Prepared checks and limits

Rust tests newly prepared: explicit mode separation/unknown rejection; actual Hills roadway-centre camera sample/direction; typed rejection of physical/parented camera; actual write helper keeps inactive/wrong-target Transform unchanged and applies the frame only to active actual-primary-target camera. Existing tests retained. No Cargo/native/build run. Rustfmt/check and git apply --check only.

Three synthetic Python controls PASS: fixed-schema data with actual player4.37m validates only as pending fixed supplement and fails V1; original player schema still validates V1 and fails V2; invalid physical-camera/legacy400label rejects V2. Fake4x4blue PNGs are temporary parser fixtures and were removed, not native pixel evidence. Python syntax passes. Finalpins identify source base, candidate and helpers; no main/runtime/source changes applied.
