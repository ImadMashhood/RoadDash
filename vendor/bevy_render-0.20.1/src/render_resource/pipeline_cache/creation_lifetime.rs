//! Lifetime fence for PipelineCache producers and their asynchronous creations.
//! This is not a GPU-idle fence. New cache construction concurrent with a drain,
//! unrelated wgpu work and external GPU resource clones are outside its contract.
use alloc::sync::Arc;
use core::{
    future::Future,
    pin::Pin,
    task::{Context, Poll},
};
use std::{
    sync::{Condvar, Mutex, OnceLock},
    time::{Duration, Instant},
};

/// Result of a bounded wait for this module's cache-producer and async-job lifetimes.
/// This result does not establish universal device, queue or GPU resource idleness.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PipelineCreationShutdown {
    /// All tracked cache producers and asynchronous creation lifetimes ended.
    Complete,
    /// The deadline elapsed while tracked lifetimes remained; shutdown is incomplete.
    Pending {
        /// Cache producers that can still enqueue work or are dropping their fields.
        live_producers: usize,
        /// Creation jobs whose future or unconsumed output still owns resources.
        live_jobs: usize,
    },
}
#[derive(Default, Debug)]
struct Counts {
    producers: usize,
    jobs: usize,
}
#[derive(Default, Debug)]
struct Tracker {
    counts: Mutex<Counts>,
    changed: Condvar,
}
static TRACKER: OnceLock<Arc<Tracker>> = OnceLock::new();
fn global() -> &'static Arc<Tracker> {
    TRACKER.get_or_init(|| Arc::new(Tracker::default()))
}

/// Wait at most `timeout` after the application runner and existing cache
/// producers have been dropped. Complete covers only this module's producers,
/// asynchronous creation futures, their captures and unconsumed results.
/// It is not universal device/queue idle or a guarantee that timeout is safe
/// for driver teardown. No new PipelineCache may be constructed concurrently.
pub fn wait_for_pipeline_creation_shutdown(timeout: Duration) -> PipelineCreationShutdown {
    global().wait(timeout)
}
impl Tracker {
    fn wait(&self, timeout: Duration) -> PipelineCreationShutdown {
        let started = Instant::now();
        let mut counts = self.counts.lock().unwrap_or_else(|e| e.into_inner());
        loop {
            if counts.producers == 0 && counts.jobs == 0 {
                return PipelineCreationShutdown::Complete;
            }
            let Some(left) = timeout.checked_sub(started.elapsed()) else {
                return PipelineCreationShutdown::Pending {
                    live_producers: counts.producers,
                    live_jobs: counts.jobs,
                };
            };
            let (next, _) = self
                .changed
                .wait_timeout(counts, left)
                .unwrap_or_else(|e| e.into_inner());
            counts = next;
        }
    }
    fn producer(self: &Arc<Self>) -> ProducerLease {
        let mut counts = self.counts.lock().unwrap_or_else(|e| e.into_inner());
        counts.producers = counts
            .producers
            .checked_add(1)
            .expect("pipeline producer count overflow");
        ProducerLease(self.clone())
    }
    fn job(self: &Arc<Self>) -> Arc<JobLease> {
        let mut counts = self.counts.lock().unwrap_or_else(|e| e.into_inner());
        counts.jobs = counts
            .jobs
            .checked_add(1)
            .expect("pipeline job count overflow");
        Arc::new(JobLease(self.clone()))
    }
}
#[derive(Debug)]
pub(super) struct ProducerLease(Arc<Tracker>);
impl ProducerLease {
    pub(super) fn new() -> Self {
        global().producer()
    }
}
impl Drop for ProducerLease {
    fn drop(&mut self) {
        let mut counts = self.0.counts.lock().unwrap_or_else(|e| e.into_inner());
        counts.producers = counts
            .producers
            .checked_sub(1)
            .expect("unreserved pipeline producer");
        self.0.changed.notify_all();
    }
}
#[derive(Debug)]
struct JobLease(Arc<Tracker>);
impl Drop for JobLease {
    fn drop(&mut self) {
        let mut counts = self.0.counts.lock().unwrap_or_else(|e| e.into_inner());
        counts.jobs = counts.jobs.checked_sub(1).expect("unreserved pipeline job");
        self.0.changed.notify_all();
    }
}
/// Public because CachedPipelineState exposes the task type. Extraction is
/// private to pipeline_cache, whose live producer covers installed resources.
#[derive(Debug)]
pub struct TrackedPipelineCreationResult<T> {
    // MUST stay first: unconsumed output resources drop before the final lease.
    value: Option<T>,
    // MUST stay last, overlapping the future carrier's independent Arc owner.
    _job: Arc<JobLease>,
}
impl<T> TrackedPipelineCreationResult<T> {
    pub(super) fn into_inner(mut self) -> T {
        self.value.take().expect("creation result consumed once")
    }
}
pub(super) struct TrackedCreation<F> {
    // MUST stay first: cancellation destroys future captures before its lease.
    inner: Pin<Box<F>>,
    // MUST stay last. Reserve BEFORE spawn, including a never-polled future.
    job: Arc<JobLease>,
}
impl<F> TrackedCreation<F> {
    pub(super) fn new(inner: F) -> Self {
        Self::with_tracker(inner, global())
    }
    fn with_tracker(inner: F, tracker: &Arc<Tracker>) -> Self {
        let job = tracker.job();
        Self {
            inner: Box::pin(inner),
            job,
        }
    }
}
impl<F: Future> Future for TrackedCreation<F> {
    type Output = TrackedPipelineCreationResult<F::Output>;
    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        let this = self.get_mut();
        match this.inner.as_mut().poll(cx) {
            Poll::Pending => Poll::Pending,
            Poll::Ready(value) => Poll::Ready(TrackedPipelineCreationResult {
                value: Some(value),
                _job: this.job.clone(),
            }),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{sync::mpsc, task::Waker};
    struct Witness {
        tracker: Arc<Tracker>,
        drops: Arc<Mutex<Vec<&'static str>>>,
        label: &'static str,
    }
    impl Drop for Witness {
        fn drop(&mut self) {
            let counts = self.tracker.counts.lock().unwrap();
            assert!(
                counts.jobs > 0 || counts.producers > 0,
                "resource cleanup escaped lifetime"
            );
            self.drops.lock().unwrap().push(self.label);
        }
    }
    struct Ready {
        capture: Witness,
        output: Option<Witness>,
    }
    impl Future for Ready {
        type Output = Witness;
        fn poll(mut self: Pin<&mut Self>, _: &mut Context<'_>) -> Poll<Witness> {
            let _ = &self.capture;
            Poll::Ready(self.output.take().unwrap())
        }
    }
    fn witness(
        t: &Arc<Tracker>,
        drops: &Arc<Mutex<Vec<&'static str>>>,
        label: &'static str,
    ) -> Witness {
        Witness {
            tracker: t.clone(),
            drops: drops.clone(),
            label,
        }
    }
    #[test]
    fn queued_never_polled_cancellation_covers_capture_and_output_drop() {
        let tracker = Arc::new(Tracker::default());
        let drops = Arc::new(Mutex::new(vec![]));
        let future = TrackedCreation::with_tracker(
            Ready {
                capture: witness(&tracker, &drops, "future"),
                output: Some(witness(&tracker, &drops, "unpolled output")),
            },
            &tracker,
        );
        assert_eq!(
            tracker.wait(Duration::ZERO),
            PipelineCreationShutdown::Pending {
                live_producers: 0,
                live_jobs: 1
            }
        );
        drop(future);
        assert_eq!(*drops.lock().unwrap(), vec!["future", "unpolled output"]);
        assert_eq!(
            tracker.wait(Duration::ZERO),
            PipelineCreationShutdown::Complete
        );
    }
    #[test]
    fn ready_unconsumed_output_keeps_reservation_after_future_drops() {
        let tracker = Arc::new(Tracker::default());
        let drops = Arc::new(Mutex::new(vec![]));
        let mut future = Box::pin(TrackedCreation::with_tracker(
            Ready {
                capture: witness(&tracker, &drops, "future"),
                output: Some(witness(&tracker, &drops, "result")),
            },
            &tracker,
        ));
        let Poll::Ready(output) = future
            .as_mut()
            .poll(&mut Context::from_waker(Waker::noop()))
        else {
            panic!("ready control");
        };
        drop(future);
        assert_eq!(
            tracker.wait(Duration::ZERO),
            PipelineCreationShutdown::Pending {
                live_producers: 0,
                live_jobs: 1
            }
        );
        drop(output);
        assert_eq!(*drops.lock().unwrap(), vec!["future", "result"]);
        assert_eq!(
            tracker.wait(Duration::ZERO),
            PipelineCreationShutdown::Complete
        );
    }
    #[test]
    fn unconsumed_error_payload_drops_before_last_lease() {
        let tracker = Arc::new(Tracker::default());
        let drops = Arc::new(Mutex::new(vec![]));
        let payload = witness(&tracker, &drops, "error payload");
        let mut future = Box::pin(TrackedCreation::with_tracker(
            core::future::ready(Err::<(), _>(payload)),
            &tracker,
        ));
        let Poll::Ready(output) = future
            .as_mut()
            .poll(&mut Context::from_waker(Waker::noop()))
        else {
            panic!("ready error control");
        };
        drop(future);
        assert_eq!(
            tracker.wait(Duration::ZERO),
            PipelineCreationShutdown::Pending {
                live_producers: 0,
                live_jobs: 1
            }
        );
        drop(output);
        assert_eq!(*drops.lock().unwrap(), vec!["error payload"]);
        assert_eq!(
            tracker.wait(Duration::ZERO),
            PipelineCreationShutdown::Complete
        );
    }

    #[test]
    fn output_can_drop_first_without_releasing_live_future_capture() {
        let tracker = Arc::new(Tracker::default());
        let drops = Arc::new(Mutex::new(vec![]));
        let mut future = Box::pin(TrackedCreation::with_tracker(
            Ready {
                capture: witness(&tracker, &drops, "future"),
                output: Some(witness(&tracker, &drops, "result")),
            },
            &tracker,
        ));
        let Poll::Ready(output) = future
            .as_mut()
            .poll(&mut Context::from_waker(Waker::noop()))
        else {
            panic!("ready control");
        };
        drop(output);
        assert_eq!(
            tracker.wait(Duration::ZERO),
            PipelineCreationShutdown::Pending {
                live_producers: 0,
                live_jobs: 1
            }
        );
        drop(future);
        assert_eq!(*drops.lock().unwrap(), vec!["result", "future"]);
        assert_eq!(
            tracker.wait(Duration::ZERO),
            PipelineCreationShutdown::Complete
        );
    }
    struct Blocking {
        capture: Witness,
        entered: mpsc::SyncSender<()>,
        release: mpsc::Receiver<()>,
    }
    impl Future for Blocking {
        type Output = ();
        fn poll(self: Pin<&mut Self>, _: &mut Context<'_>) -> Poll<()> {
            let _ = &self.capture;
            self.entered.send(()).unwrap();
            self.release
                .recv_timeout(Duration::from_secs(2))
                .expect("test releases fake foreign call");
            Poll::Ready(())
        }
    }
    #[test]
    fn inflight_task_cancel_keeps_reservation_until_actual_future_cleanup() {
        let tracker = Arc::new(Tracker::default());
        let drops = Arc::new(Mutex::new(vec![]));
        let (entered_tx, entered_rx) = mpsc::sync_channel(1);
        let (release_tx, release_rx) = mpsc::sync_channel(1);
        let pool = bevy_tasks::TaskPoolBuilder::new().num_threads(1).build();
        let future = TrackedCreation::with_tracker(
            Blocking {
                capture: witness(&tracker, &drops, "inflight capture"),
                entered: entered_tx,
                release: release_rx,
            },
            &tracker,
        );
        let task = pool.spawn(future);
        entered_rx.recv_timeout(Duration::from_secs(2)).unwrap();
        drop(task);
        assert_eq!(
            tracker.wait(Duration::ZERO),
            PipelineCreationShutdown::Pending {
                live_producers: 0,
                live_jobs: 1
            }
        );
        release_tx.send(()).unwrap();
        assert_eq!(
            tracker.wait(Duration::from_secs(2)),
            PipelineCreationShutdown::Complete
        );
        assert_eq!(*drops.lock().unwrap(), vec!["inflight capture"]);
    }
    #[test]
    fn producer_prevents_zero_gap_before_future_reservation_and_drops_last() {
        let tracker = Arc::new(Tracker::default());
        let drops = Arc::new(Mutex::new(vec![]));
        struct Cache {
            payload: Witness,
            _producer: ProducerLease,
        }
        let cache = Cache {
            payload: witness(&tracker, &drops, "cache resource"),
            _producer: tracker.producer(),
        };
        let _ = &cache.payload;
        assert_eq!(
            tracker.wait(Duration::ZERO),
            PipelineCreationShutdown::Pending {
                live_producers: 1,
                live_jobs: 0
            }
        );
        let future = TrackedCreation::with_tracker(core::future::ready(()), &tracker);
        drop(cache);
        assert_eq!(
            tracker.wait(Duration::ZERO),
            PipelineCreationShutdown::Pending {
                live_producers: 0,
                live_jobs: 1
            }
        );
        drop(future);
        assert_eq!(
            tracker.wait(Duration::ZERO),
            PipelineCreationShutdown::Complete
        );
    }
    #[test]
    fn bounded_timeout_does_not_claim_quiet_or_change_counts() {
        let tracker = Arc::new(Tracker::default());
        let producer = tracker.producer();
        let started = Instant::now();
        assert_eq!(
            tracker.wait(Duration::from_millis(5)),
            PipelineCreationShutdown::Pending {
                live_producers: 1,
                live_jobs: 0
            }
        );
        assert!(started.elapsed() < Duration::from_secs(2));
        drop(producer);
        assert_eq!(
            tracker.wait(Duration::ZERO),
            PipelineCreationShutdown::Complete
        );
    }
}
