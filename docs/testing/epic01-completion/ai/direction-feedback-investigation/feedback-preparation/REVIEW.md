# Private direction-aware feedback integration

`production.patch` is a four-file delta against applied main1e8 plus the separately reviewed shared-parameter patch (current main e1f27fdd region pins). No main/Cargo/native edits or runs. Private formatting and patch applicability pass; exact source/new tests remain UNCOMPILED/UNRUN.

## Decisive retained native evidence

The one trace-only original2400-tick native run remains FAILED. Raw/receipt: `/tmp/epic01-verge-decision-trace/native-raw/verge-first-brake-trace-01/native.txt` and `native-receipt/first-brake-trace-01/receipt.json`. Source545c7ea5/binarya6cdfa45 stayed frozen. All256trace rows retained in decision-rows.json. Earlier1e8/032b native failure remains separate and unchanged.

First brake, fixed13.250000265/progress833.37744: actual next waypoint equals final[-385.47693,755.9576],21.6037m away. The planner's existing goal-directed3m sphere sweep hits resident triangle210 at1.1290773m, making original_go=false. Admission therefore exits before querying its DIFFERENT actual-heading departure chord. This is not a next-waypoint3m bound failure. At14.750000295 the proxy's blocked timer reaches1.5166659 and deletes the route. At15.250000305 a new4.24264m diagonal waypoint is proxy-clear but body alignment.2304524 fails the unchanged.65 threshold; admission again stops before checking a new action.

Native observed all2400, physicaldistance2.9989979, both wheels2400, healthy100, zero actual nonsupport contact/foreign overlap, zero paved sustained ticks. Original progress/capture/error gates remain FAILED.

## Minimal policy delta

Core returns a typed transient Command retaining original_go/reverse separately from same-full-owner/same-current-waypoint checked departure continuation. Legacy tick/tick_with_goals APIs preserve original tuple behavior. New starts still require original_go=true, positive blocked desired turn and fresh unchanged actual shape/band/support/bounds certification. Ordinary, unowned and reverse behavior retain the original proxy/alignment rule.

Only an existing same-owner/same-goal nonreverse departure may provisionally reach actual admission despite false original_go. Runtime revalidates the actual motion with the same full shapes, all solids/Ground, skin/prediction band, query caps, wheel rays and original3m/65m/goal/+22m bounds. No forces/yaw/poses, corridor/goal changes or exclusions.

Each non-Clone Command is consumed once by core feedback. For a checked action, accepted actual admission resets the action-blocked counter; rejected/missing certification uses the PRE-tick blocked value plus that exact existingdt. A clear unrelated proxy cannot erase actual failures. Existing>1.5second abandonment,0.5retry and11stalled constants are retained. Owned continuation defers proxy-based expiry until this actual feedback, so a different rejected chord cannot erase a genuinely checked action. Stale owner/waypoint feedback is ignored; empty/complete/replanned paths clear ownership.

Handoff retains ownership while original_go is false, even if the desired turn has become clear. Every such tick stays under full actual checked motion. Ownership drops only when both turn and original planner go resume, or path completion/reset/abandonment occurs.

The shared parameter local/API/query functions are unchanged. `scope.json` pins byte-identical geometry/support/query-loss and parameter lookup functions. The only intentional decision changes are typed continuation admission and actual-action blocked feedback; no time/body writes or retuned constants.

## Prepared tests, all unrun

Production core tests cover accepted continuation under false proxy, actual rejection expiry under clear proxy (owned AND fresh checked starts), missing-certification expiry, full owner/goal/reverse/empty/path-complete resets, stale feedback, and ownership retention until turn plus original_go resume. Existing missing-backend test now checks typed rejected feedback.

`physical_feedback_private.rs` is a separate temporary test overlay, excluded from production.patch. It uses actual Hills+city factory ground/solids, ordinary Countdown query warmup, explicit production Rider4/attach and NORMAL production planner/engine thereafter. It seeds one captured post-first-brake pose/rotation/linear/angular velocity plus recorded Memory; no later body/input/Memory writes or manual driver. captured-brake.json joins native sample since_setup660 to trace row60 by EXACT pose+rotation, retaining real prior blocked.1/retry1.000001/stalled11.000004. Unrecorded full BikeState/solver caches/other actors preclude an exact replay claim.

One initially unowned control and one captured owned continuation are predeclared, each once/max900ticks. Both require actual initial no-overlap, original wheel supports and blocked proxy premise. Unowned first tick must brake; owned case must physically progress to the original goal station with finite/healthy/both-support/norescue/zero contact+overlap/bounds/driver checks. Results are written BEFORE assertions. No native2400/gates are replaced by this smaller regression.

The temporary `verification_helper.rs` provides only initial Memory restoration for this isolated test. It is NOT a production API or part of production.patch. `install_private_overlay.py --checkout <private checkout>` installs the four source files plus this clearly separated test overlay and refuses main/main-linked source. It never runs Cargo/native.

Coordinator commands after reviewing/installing the private overlay:

- `cargo +1.97.1 test --locked --offline -p rr_core action_feedback_tests -- --test-threads=1`
- `cargo +1.97.1 test --locked --offline -p rr_core escape::oriented -- --test-threads=1`
- `ROADDASH_DIRECTION_CAPTURE_INPUT=/tmp/epic01-direction-feedback-private/captured-brake.json ROADDASH_DIRECTION_PHYSICAL_OUT=<unique output.json> cargo +1.97.1 test --locked --offline -p road-dash --lib captured_brake_production_planner_continuation_and_unowned_start_control -- --test-threads=1 --nocapture`
- `cargo +1.97.1 test --locked --offline -p road-dash --lib game::racer_ai_tests -- --test-threads=1`

Then exact integrated required checks and original whole-world native verifier remain decisive. No closure/new IDs/performance or successful fix claim.
