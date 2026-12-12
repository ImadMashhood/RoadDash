# P03-020 retail drive/brake step — static ABI proposal / oracle UNRUN

This is a concrete bounded oracle plan, not an implementation or behavior-parity result. Only the known local verified disc, existing reference-calibration framework/derived report and static decoding were read. No retail instruction was executed, no new oracle/rule was added, no reference C++ body/table/binary/media was copied into the repository, and no accepted handling/rig/default wiring changed. Private static text remains only at the ignored paths/hash-pinned in STATIC_ABI.json. Initial narrow decoding began midinstruction and is not used for boundary proof; the metadata below uses section-base decoding, actual direct call targets and padding boundaries. Static ABI confidence is not dynamic execution proof.

Fresh exact local hashes match the existing supported release:

- ROADRASH.EXE:73d7f9744b5b1a9482b3909950cdf3fe34119fe13d023b031e9c6739a60f18a2.
- DATA/BIKESPEC.RSC:8a1fca1e55929ad4bbb59efc4938e5acfc0757440f68995302313cf7531e25e7.

STATIC_ABI.json records PE32/i386 base0x400000, code-range SHA256s, exact objdump version, private metadata hashes and existing60-case aggregate sign facts. No disassembly body/raw opcode bytes or tuning table is distributed. R01 implementation/source reuse rights remain unverified; local access does not grant redistribution or complete handling parity.

## Exact step entries, exits and observed register ABI

These are not the existing0x405ea0–0x406069 calibration initializer.

| Bounded routine | Entry / exclusive code end | Inputs / known exits |
|---|---|---|
|Drive dispatcher|0x40acd0 /0x40ad08|ECX=actor,EDX=mode.1 loads drive target and tail-enters throttle;2 loads brake target and tail-enters brake; other modes choose zero-target release by signed memory. Proposed API supports only declared0/1/2.|
|Throttle step|0x40adb0 /0x40ae9f|ECX=actor,EDX=signed requested target; RET at0x40ae66,0x40ae7b,0x40ae8f or0x40ae9e. Fallback direct CALL at0x40ae96→0x40aea0.|
|Brake step|0x40aea0 /0x40af43|ECX=actor,EDX=signed requested target; RET at0x40af2f or0x40af42; no further calls.|
|Normal player input caller slice|0x43489b /stop-before0x4348ed|EDI=actor, current input word/global mode supplied. Baseline mode byte0, input bits0..3 and actor flag0x20 clear only. This is a caller **slice**, not a whole-race function/return.|
|Flag0x20-clear helper|0x40b170 /0x40b19a|ECX=actor; supported flag0x20-clear path returns0x40b199 without its optional external call. Other path is unsupported for this first oracle.|

The direct step functions take no stack arguments; ECX is an observed object-pointer register, EDX a mode/target register. Do not infer an undocumented C++ calling-convention name or an EAX return-value contract. EBX/ESI/EDI are pushed/restored, EBP untouched; EAX/EDX/EFLAGS are scratch, while both object output channels must be compared. A direct-call sentinel should be reached with ESP=initialESP+4, not by stopping before the native stores/RET.

The dispatcher receives a **mode**, not input bitmask3. Static caller facts show throttle bit1 is processed first and brake bit2 afterward; both bits call the dispatcher twice, modes1 then2. Passing3 once would instead take the release path and would be an invalid oracle premise. The slice also calls0x40b170 when throttle is absent. Nonzero global special-mode byte can call0x40ad10; that branch is explicitly unsupported initially, rather than hooked out or guessed. This does not execute/verify the complete60Hz race caller.

## Narrow object/global contract

| Actor offset | Size / role for proposed oracle |
|---|---|
|+0x18|i32 native step multiplier; baseline1, synthetic boundary2. Not labeled seconds or verified elapsed-time units.|
|+0xc0|flags byte;0x10 selects a special brake/fallback branch.0x20 multiplier branch is excluded in the first scoped oracle. No guessed gameplay name.|
|+0xec|signed native scalar-speed channel; negative/zero/positive branches, not SI m/s.|
|+0x114|i32 native output channel, written by throttle/brake; not silently called Newtons.|
|+0x23c|i32 gear coefficient selector; first baseline holds it at0, with declared synthetic selector bounds only. Gear shifting remains out of scope.|
|+0x240|persistent signed drive/brake memory, read and written.|
|+0x244|byte whose nonzero branch suppresses throttle output while memory still updates; semantic gameplay name unverified.|
|+0x260,+0x264,+0x268|drive target/rise/return, already calibrated by existing840-comparison work.|
|+0x27c,+0x280,+0x284|brake target/rise/return, already calibrated; retain actual negative signs.|
|+0x1d0+16×selector|i32 gear coefficient read on positive throttle memory. Use the verified SPEC-to-object field accessor for baseline selector0, not a RoadDash-authored ratio.|

Observed globals:0x4642d8 selected-player pointer and0x4753c4 signed gate/counter affect throttle fallback;0x465a2c is read only on the excluded0x20 multiplier branch. Caller-slice-only globals are0x4b7ed0 input word and0x476c98 special-mode byte (required0 in first scope). The special throttle0x40ad10 additionally reads0x4b7e78 and is not silently included. These are explicit native cells, not copied tables.

The retained existing60-case derived calibration report has60 positive drive targets/rates and60 **negative** brake targets/rates. This is aggregate metadata, not a redistributed table. Static brake comparisons are not a generic symmetric move_toward: literal signed comparisons, low32 products, wraparound, negation and arithmetic shifts matter. Some branches compare current memory or a signed difference rather than the intuitive absolute gap. The future oracle must resolve those exact behaviors before authoring the rule; do not “correct” unusual native arithmetic or assume all rates positive.

## Proposed execution bounds — only after Root review

Reuse pinned Unicorn2.1.4 and the existing hash-first PE/SPEC framework. Reject missing/wrong hashes **before** mapping or using any address; reject wrong version/PE32/base/section coverage and every unsupported branch/input instead of skipping it. Do not patch native instructions or replace arithmetic calls with Python results.

Map the actual image read/execute with section-derived protections, a separate scratch actor page (e.g. existing0x1001000 arena) and a bounded scratch stack. Permit instruction fetch only at the exact declared routine regions/verified instruction boundaries and the explicit stop sentinel; reject padding, unknown call targets, unmapped fetch or other image code. Dispatcher/throttle/brake contain15/78/61 nonpadding static instructions, no loops and only the known throttle→brake call. A256-instruction direct-dispatch ceiling is conservative over this acyclic154-instruction union. The two-dispatch caller slice plus permitted no-op helper fits a512-instruction tick ceiling; the helper's optional0x436830 call is prohibited because flag0x20 is unsupported. The special0x40ad10 path is likewise a hard failure, not a stub.

Data hooks allow reads only from the listed actor cells, selected coefficient, declared globals and scratch stack. Actor writes may touch **only+0x114 and+0x240**; surround other bytes with canaries and fail any out-of-contract read/write even if its page is mapped. Do not zero-fill unmodeled fields and mistake that for an ABI. Direct fallback depth uses at most28 bytes below initialESP plus its return word; the caller slice adds one return frame, at most32 below its initialESP. A separately mapped stack page is storage, not permission to accept unexpected accesses. Assert preserved registers, stack balance and unchanged image/global/actor canaries. Baseline actor gear0, flag0x20 clear and normal-mode byte0 are explicit preconditions; unknown/unbounded selectors or caller bits are unsupported, not alleged original behavior.

The first optional comparison can use all15 SPEC records/four existing explicit rider inputs, baseline native step1/gear0 and a predeclared64-tick input sequence (16 throttle,16 release,16 brake,16 both). Keep persistent memory between steps and compare **both memory and output every tick**. This is60 finite traces, not a claim to cover every gear/surface/nitro path. A separate finite synthetic matrix should cover clamp boundaries, sign changes, zero scalar speed, reverse sign, output-inhibit byte, flag0x10/fallback, selected-player counter, wrap/NEG/SAR edge cases and unsupported0x20/special-mode/address traps. Record exact case set/coverage, first mismatch and aggregate counts; leave table-dependent traces private under output/testing. No execution is performed by this plan.

### Illustrative synthetic expectations — not yet retail-executed

Independently chosen integers can make the future CI contract concrete without using a retail table: drive target100/rise10/return7, brake target−80/rise−4/return−8, coefficient65536, step1, clear flags/output-inhibit and positive scalar speed. Literal static arithmetic predicts throttle from memory95 clamps to100/output100; release from95 gives88/output88; throttle then brake gives96/output0, while the reversed call order gives100/output100. Brake at scalar speed0 clears memory/output. Nonzero output-inhibit can give memory100/output0. These are **proposed hand-calculated fixtures awaiting oracle confirmation**, not executed results or a source/default tuning recommendation. A reverse-speed case should distinguish native negation-before-arithmetic-shift from negating an already-rounded result; overflow/INT_MIN cases must retain low32 and SAR semantics. Do not assume monotonic or symmetric behavior for every signed-brake branch merely because these examples are small.

## Independently authored implementation / normal CI proposal

After the bounded oracle is reviewed and establishes results, add only a reference-domain native-integer state step (never a live vehicle/input adapter). Reuse existing rr_content SPEC validation and rr_core calibration. Normal CI uses hand-authored synthetic coefficients/memory and exact signed arithmetic cases without proprietary files or Unicorn; the optional local tool fails explicitly if files/dependency/hash/coverage are unavailable. Do not autoinstall or silently skip. The ordinary P03-020 gate remains open for actual gears, full speed/traction/surface/trig/nitro/condition/motion/rights work.

The accepted content/handling.json, player controls, masses, joints/muscles, force laws, collision/recovery, saves and rendering are untouched. No new task ID, default change, legal clearance or full reference reproduction claim follows. Root approval is required before new oracle execution or rule implementation; this packet supplies only reviewed factual preparation.
