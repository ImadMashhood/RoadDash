# Valley Low native investigation

The original accepted-native run failed after the first exact remount and ended
with RecoveryBlocked during the second crash. Its failed summary and log remain
in [accepted-native](../../ai/accepted-native/valley-recovery-low-summary.json).

These five repeats passed both remounts. They do not explain or resolve the original
failure, prove deterministic recovery, or authorize a policy/physics change. The
render-frame-driven setup can encounter different fixed-step states. Diagnostic
logging itself can disturb timing; filtered-trace suppresses first-crash output,
and immutable-e5-repeat uses the untouched original binary with no trace.

[Metadata](metadata.json) records exact receipt binary hashes, commands, explicit
overrides, source differences and retained file hashes. Only native text, receipts
and smoke metrics are archived here; screenshots, performance streams and binaries
are deliberately outside this compact evidence set. Functional GPU runs make no
performance or human-feel approval claim.
