// PRIVATE cfg(test) insertion into discovery::tests; UNCOMPILED / UNRUN.
// Real loopback DHT and public RequestFilter; no runtime or dependency patch.
#[derive(Clone, Debug)]
struct DelayOwnedGuest {
    armed: std::sync::Arc<std::sync::atomic::AtomicBool>,
    guest_port: std::sync::Arc<std::sync::atomic::AtomicU16>,
    calls: std::sync::Arc<std::sync::atomic::AtomicUsize>,
    completed: std::sync::Arc<std::sync::atomic::AtomicUsize>,
    elapsed_ns: std::sync::Arc<std::sync::atomic::AtomicU64>,
}
impl mainline::RequestFilter for DelayOwnedGuest {
    fn allow_request(
        &self,
        _request: &mainline::RequestSpecific,
        from: std::net::SocketAddrV4,
    ) -> bool {
        if self.armed.load(Ordering::SeqCst)
            && from.ip().is_loopback()
            && from.port() == self.guest_port.load(Ordering::SeqCst)
        {
            self.calls.fetch_add(1, Ordering::SeqCst);
            let begin = Instant::now();
            // Deliberately between old250ms and installed production2s, not tuning.
            thread::sleep(Duration::from_millis(250) * 2);
            self.elapsed_ns.fetch_add(
                u64::try_from(begin.elapsed().as_nanos()).expect("bounded test delay"),
                Ordering::SeqCst,
            );
            self.completed.fetch_add(1, Ordering::SeqCst);
        }
        true
    }
}
#[derive(Debug)]
struct DelayedLoopbackOutcome {
    exact_endpoint_found: bool,
    delayed_requests: usize,
    completed_delays: usize,
    server_delay_ns: u64,
    batches: usize,
    query_elapsed: Duration,
    stop_reason: &'static str,
}
fn run_delayed_loopback_control(request_timeout: Duration) -> DelayedLoopbackOutcome {
    use std::sync::atomic::{AtomicU16, AtomicU64, AtomicUsize};
    let filter = DelayOwnedGuest {
        armed: Arc::new(AtomicBool::new(false)),
        guest_port: Arc::new(AtomicU16::new(0)),
        calls: Arc::new(AtomicUsize::new(0)),
        completed: Arc::new(AtomicUsize::new(0)),
        elapsed_ns: Arc::new(AtomicU64::new(0)),
    };
    let server = mainline::Dht::builder()
        .server_mode()
        .no_bootstrap()
        .bind_address(Ipv4Addr::LOCALHOST)
        .server_settings(mainline::ServerSettings {
            filter: Box::new(filter.clone()),
            ..Default::default()
        })
        .build()
        .expect("owned loopback server");
    let cancel = AtomicBool::new(false);
    let prepare_deadline = Instant::now() + Duration::from_secs(8);
    let server_async = server.clone().as_async();
    let address = bounded(server_async.info(), prepare_deadline, &cancel)
        .expect("bounded server readiness")
        .local_addr();
    assert!(address.ip().is_loopback());
    let make = || {
        mainline::Dht::builder()
            .bootstrap(&[address])
            .bind_address(Ipv4Addr::LOCALHOST)
            .request_timeout(request_timeout)
            .build()
            .expect("owned loopback client")
    };
    let host = make();
    let guest = make();
    let host_async = host.clone().as_async();
    let guest_async = guest.clone().as_async();
    assert_eq!(bounded(host_async.bootstrapped(), prepare_deadline, &cancel), Some(true));
    assert_eq!(bounded(guest_async.bootstrapped(), prepare_deadline, &cancel), Some(true));
    assert!(matches!(
        bounded(host_async.announce_peer(NAMESPACE.into(), Some(47654)), prepare_deadline, &cancel),
        Some(Ok(_))
    ));
    let guest_addr = bounded(guest_async.info(), prepare_deadline, &cancel)
        .expect("bounded guest identity")
        .local_addr();
    assert!(guest_addr.ip().is_loopback());
    filter.guest_port.store(guest_addr.port(), Ordering::SeqCst);
    filter.armed.store(true, Ordering::SeqCst);
    let begin = Instant::now();
    let deadline = begin + Duration::from_secs(8);
    let mut peers = guest_async.get_peers(NAMESPACE.into());
    let mut exact_endpoint_found = false;
    let mut batches = 0;
    let stop_reason = loop {
        match bounded(peers.next(), deadline, &cancel) {
            Some(Some(batch)) => {
                batches += 1;
                if batch.iter().any(|peer| peer.port() == 47654 && peer.ip().is_loopback()) {
                    exact_endpoint_found = true;
                    break "exact_endpoint";
                }
            }
            Some(None) => break "dht_stream_ended",
            None => break "outer_absolute_deadline",
        }
    };
    let query_elapsed = begin.elapsed();
    // Finish only this owned finite delay within the SAME8s; no unbounded join.
    let delay_finished = std::future::poll_fn(|_| {
        if filter.completed.load(Ordering::SeqCst) > 0 {
            Poll::Ready(())
        } else {
            Poll::Pending
        }
    });
    assert_eq!(bounded(delay_finished, deadline, &cancel), Some(()), "delayed server was never exercised");
    DelayedLoopbackOutcome {
        exact_endpoint_found,
        delayed_requests: filter.calls.load(Ordering::SeqCst),
        completed_delays: filter.completed.load(Ordering::SeqCst),
        server_delay_ns: filter.elapsed_ns.load(Ordering::SeqCst),
        batches,
        query_elapsed,
        stop_reason,
    }
}
#[test]
fn delayed_owned_loopback_response_respects_actual_request_expiry() {
    let old = run_delayed_loopback_control(Duration::from_millis(250));
    eprintln!("old250ms mechanism control: {old:?}");
    assert!(old.delayed_requests > 0 && old.completed_delays > 0);
    assert!(old.server_delay_ns >= 500_000_000);
    assert!(!old.exact_endpoint_found, "expired real response unexpectedly accepted: {old:?}");
    let production = run_delayed_loopback_control(mainline::DEFAULT_REQUEST_TIMEOUT);
    eprintln!("production-default mechanism control: {production:?}");
    assert_eq!(mainline::DEFAULT_REQUEST_TIMEOUT, Duration::from_secs(2));
    assert!(production.delayed_requests > 0 && production.completed_delays > 0);
    assert!(production.server_delay_ns >= 500_000_000);
    assert!(production.exact_endpoint_found, "game endpoint missing from delayed isolated network: {production:?}");
    // Fields intentionally observed, not additional numerical acceptance thresholds.
    let _ = (old.batches, old.query_elapsed, old.stop_reason,
             production.batches, production.query_elapsed, production.stop_reason);
}
