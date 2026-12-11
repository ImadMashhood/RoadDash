# Standalone Linux real-DHT qualification

Three exact one-test runs passed once each; no retries or assertion changes. `rustc --test` completed with exit0 in0.322s and empty compiler JSONL. Rust1.97.1; existing mainline8.0.1 and futures-lite rlibs/fingerprints linked read-only from ROOT target, output only under this private directory. The mainline declared futures-lite fingerprint exactly matches the selected futures-lite artifact. All pinned source/rlib/fingerprint/lock/toolchain bytes are unchanged afterward. No Cargo/shared-target writes, GUI/native game, Windows execution or performance claim.

| Exact test | Result | Actual observation |
| --- | --- | --- |
|original250ms_diagnostic|1pass/0fail|announce312.066ms; guest budget7.687934s; one batch/one exact loopback47654 endpoint; total362.431ms|
|delayed_owned_loopback_response_respects_actual_request_expiry|1pass/0fail|old250ms: actual owned server delayed500.075ms, no endpoint, zero batches, stream ended362.737ms; default2s: actual delay500.075ms, exact endpoint/one batch543.649ms|
|production_default_diagnostic|1pass/0fail|announce2.104258s; guest budget5.895742s; exact endpoint/one batch; total2.154606s|

The control delays only the armed owned guest source port after actual bootstrap and announcement through public ServerSettings/RequestFilter. Both variants use real local UDP/DHT nodes and normal server responses, fresh topology, same8s deadline, no reannouncement or lookup retry. Each variant observed two delayed requests and one completed delay at receipt snapshot; the standalone process subsequently exited naturally and no child remains. These counts are retained rather than described as one packet or a completed universal DHT drain.

This is positive evidence that the test's custom250ms per-datagram expiry can end a lookup before a real delayed response even while most of the outer8s remains, whereas the installed default/production2s accepts it. The original Windows failure has no recorded timing, so its cause is **not proven**. In the unperturbed Linux test, the original250ms topology also passed; it is not relabeled a RED reproduction.

The separate candidate changes only the fixture request expiry to mainline::DEFAULT_REQUEST_TIMEOUT (same2s already used by production), leaving the8s outer bound and exact endpoint assertion intact. This is a production-policy alignment supported by a controlled mechanism, not an arbitrary larger timeout or permission to ignore future Windows failures. Any main promotion remains root-reviewed and requires appropriate full/default/offline and real Windows CI checks. Runtime discovery policy remains untouched during this qualification.

See receipt.json for commands, dependency features/fingerprints, selected environment, source/artifact SHA256 fences and each raw log. The original Windows full log/excerpt and private diagnostic/candidate patches remain in the parent folder. No source/acceptance/checklist changes were made by the qualification.
