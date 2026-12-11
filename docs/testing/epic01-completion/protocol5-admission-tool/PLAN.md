# Protocol5 raw-peer admission runner follow-up — PRIVATE / UNRUN

Only tools/test_online_admission.py changes. The current live tools search found no other hardcoded protocol4 value: run_online_latency_check.py uses actual game clients, not raw protocol IDs; online_latency_proxy.py forwards bytes. Historical docs and evidence remain unchanged.

PROTOCOL becomes5, explicit LEGACY_PROTOCOL stays literal4. The real raw Hello peer loop retains wrong-secret rejection and the original old-protocol rejection, now expressly4, and adds future6 rejection. Each demands actual socket closure AND zero Welcome messages. Default raw Hello/Probe peers use5. Existing private-Probe unavailable, countdown>=14.5s, late moving-bot takeover pose/progress continuity, disconnect bot restoration, out-of-range input rejection, fourteen unique slots/full overflow rejection and host shutdown/disconnect predicates remain exactly unchanged. Receipt reports protocol IDs/rejection IDs only; no room code, secret or credentials are added. The current base script had old-protocol but no distinct future case; this patch makes both directions explicit rather than silently renaming an old gate.

AST parsed only. This does NOT pass any raw admission/network test. Do NOT run against old8f/cffa protocol4 binary: need the actual newly compiled protocol5 release and its fresh source/binary receipt.

## Exact workload after root release grant

Within the newly frozen1198-source protocol5 checkout (FROZENROOT), with a fresh nonexistent OUT directory:

`python3 FROZENROOT/tools/test_online_admission.py --binary FROZENROOT/road-dash --output OUT --port PORT`

The script itself launches exactly:
`FROZENROOT/road-dash --online-test-node host 127.0.0.1:PORT OUT/host.json`

Use a root-owned short loopback port allocated immediately before launch. This is real production-network/gameplay headless authority, no GPU/window/art/recovery/native-platform claim. All raw peers remain loopback only, DHT/UPnP off. Keep the original admission assertions, no retry/threshold change.

## Bounded outer ownership/fences

- Resolve fresh release receipt. Verify its source_manifest_sha256 with the existing run_native14.py::source_snapshot(FROZENROOT) and binary_sha256 with digest(road-dash), BEFORE any launch. Verify the exact separate runner file SHA (tools admission isn't included in the existing1198 compiled-source fence); pin this script as runner provenance. After runner-only apply, original compiled-source manifest remains unchanged. Use an immutable frozen script copy matching candidate SHA; do not assume main tools and binary were frozen together.
- OUT must not exist. Use OUT.parent for a small outer execution receipt and runner stdout/stderr log; let the original script create OUT with exist_ok=False. Set a private HOME-independent save/settings/TMPDIR/log directory under the fresh run. Clean inherited ROADDASH_* then set only explicit DHT0/UPnP0, isolated save/settings/log paths as needed; don't print or serialize inherited environment/room codes. The original script supplies its per-run TMPDIR/advertise address.
- Outer wrapper Popen([sys.executable, script,...], start_new_session=True), cwd=FROZENROOT. Runner AND its host inherit this owned process group (the original runner does not start another session). Record runner PID/PGID, actual resolved paths, binary/script/source hashes and start time. No host secret or peer Hello payload in receipt/stdout. Host log necessarily retains the original local fixture HOST_CODE line; keep raw log private and do not print it during status polling.
- Bounded180s outer watchdog; original inner deadlines stay unchanged. On timeout, KeyboardInterrupt or SIGINT/SIGTERM/SIGHUP, signal ONLY owned PGID with SIGTERM, allow3s, then SIGKILL and wait/reap. On success/failure also confirm owned group has no remaining live descendants; the script's intentional host termination is itself an original admission gate. Avoid broad pkill/pattern matching or killing unrelated ports. Record interruption/cleanup, do not claim a timeout pass.
- ALWAYS hash source+binary+script again and preserve exit status/failed raw log. A source, binary or runner hash mismatch invalidates the run. On success require original receipt.passed true, protocol5, explicit legacy4/future6 rejection fields and both event labels, and all original gate events. Keep raw host.json/log/receipt with SHA manifest; do not replace an earlier failed directory. Do not scan/print HOST_CODE or serialize room credentials into the curated report.
- This is a single predeclared attempt. Any native loopback latency/recovery tests are separate original runners; don't substitute this admission proof for their snapshot/recovery assertions.
