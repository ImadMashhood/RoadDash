// PRIVATE TEMPORARY test overlay only. Do not include this in production.patch.
// Initial-state reconstruction from the retained native row; no later writes.
pub struct VerificationSnapshot {
    pub best_progress: Option<f32>,
    pub stalled: f32,
    pub retry: f32,
    pub blocked: f32,
    pub path: Vec<[f32; 2]>,
    pub heading: Option<[f32; 2]>,
    pub reverse: bool,
    pub backward: bool,
    pub owner: u64,
    pub departing: bool,
}
impl Memory {
    pub fn restore_verification_snapshot(snapshot: VerificationSnapshot) -> Self {
        let mut oriented = oriented::State::default();
        oriented.synchronize(
            snapshot.owner,
            snapshot.path.first().copied(),
            snapshot.backward,
        );
        oriented.departing = snapshot.departing;
        Self {
            best_progress: snapshot.best_progress,
            stalled: snapshot.stalled,
            retry: snapshot.retry,
            blocked: snapshot.blocked,
            path: snapshot.path,
            heading: snapshot.heading,
            oriented,
            reverse: snapshot.reverse,
            backward: snapshot.backward,
        }
    }
}
