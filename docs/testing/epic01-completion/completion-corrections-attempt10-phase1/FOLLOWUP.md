# Formatting-only integration correction

Attempt10 stops at fmt before Clippy/tests/build: the added `let mut deficit` exceeds rustfmt width and needs one line wrap in mounted_support.rs. Original217e19ba source/archive/log remains unchanged. Apply exactly rustfmt output and refresh that registered source hash; no expression, predicate, scalar, tolerance or behavior changes. All required commands restart on the corrected source in attempt11, with the same separately pinned auxiliary inputs. No test/native pass is attributed to attempt10.
