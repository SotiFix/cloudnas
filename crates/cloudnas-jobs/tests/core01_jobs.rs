//! CORE-01 job tests: legal transitions only, bounded progress, bounded queues and
//! bounded events with resync (T-038 slice; no OS work involved).

use cloudnas_jobs::{EventKind, JobError, JobStore, State};

#[test]
fn normal_lifecycle_produces_ordered_events() {
    let mut store = JobStore::new(4, 8, 32);
    let id = store.submit().expect("queue has room");
    assert_eq!(store.state(id), Some(State::Queued));
    store.start(id).expect("queued job starts");
    store.progress(id, 50).expect("progress within bounds");
    store.succeed(id).expect("running job succeeds");

    assert_eq!(store.state(id), Some(State::Succeeded));
    let kinds: Vec<EventKind> = store
        .events()
        .since(0)
        .expect("nothing evicted")
        .iter()
        .map(|event| event.kind)
        .collect();
    assert_eq!(
        kinds,
        vec![
            EventKind::Queued,
            EventKind::Started,
            EventKind::Progress(50),
            EventKind::Finished(State::Succeeded),
        ]
    );
}

#[test]
fn terminal_jobs_never_change() {
    let mut store = JobStore::new(4, 8, 32);
    let id = store.submit().expect("room");
    store.start(id).expect("start");
    store.fail(id).expect("fail");

    assert!(matches!(
        store.succeed(id),
        Err(JobError::InvalidTransition { .. })
    ));
    assert!(matches!(
        store.cancel(id),
        Err(JobError::InvalidTransition { .. })
    ));
    assert!(matches!(
        store.progress(id, 10),
        Err(JobError::InvalidTransition { .. })
    ));
    assert_eq!(store.state(id), Some(State::Failed));
}

#[test]
fn illegal_transitions_are_refused() {
    let mut store = JobStore::new(4, 8, 32);
    let id = store.submit().expect("room");

    assert!(matches!(
        store.succeed(id),
        Err(JobError::InvalidTransition { .. })
    ));
    assert!(matches!(
        store.progress(id, 5),
        Err(JobError::InvalidTransition { .. })
    ));
    assert_eq!(store.state(id), Some(State::Queued));
    assert_eq!(store.start(999), Err(JobError::UnknownJob(999)));
}

#[test]
fn queued_and_running_jobs_can_be_cancelled() {
    let mut store = JobStore::new(4, 8, 32);
    let queued = store.submit().expect("room");
    let running = store.submit().expect("room");
    store.start(running).expect("start");

    store.cancel(queued).expect("queued cancels");
    store.cancel(running).expect("running cancels");
    assert_eq!(store.state(queued), Some(State::Cancelled));
    assert_eq!(store.state(running), Some(State::Cancelled));
}

#[test]
fn progress_is_bounded_and_monotonic() {
    let mut store = JobStore::new(4, 8, 32);
    let id = store.submit().expect("room");
    store.start(id).expect("start");

    assert_eq!(
        store.progress(id, 101),
        Err(JobError::ProgressOutOfRange(101))
    );
    store.progress(id, 60).expect("forward progress");
    assert_eq!(
        store.progress(id, 40),
        Err(JobError::ProgressRegressed { from: 60, to: 40 })
    );
    store.progress(id, 60).expect("repeat is accepted");
    store.progress(id, 100).expect("100 is allowed");
    assert_eq!(store.state(id), Some(State::Running { progress: 100 }));
}

#[test]
fn active_job_limit_is_enforced() {
    let mut store = JobStore::new(2, 8, 32);
    let first = store.submit().expect("room");
    store.submit().expect("room");
    assert_eq!(store.submit(), Err(JobError::QueueFull));

    store.start(first).expect("start");
    store.succeed(first).expect("finish");
    assert!(store.submit().is_ok(), "finishing frees an active slot");
}

#[test]
fn retained_jobs_are_bounded_by_evicting_oldest_terminal() {
    let mut store = JobStore::new(1, 2, 32);
    let first = store.submit().expect("room");
    store.start(first).expect("start");
    store.succeed(first).expect("finish");
    let second = store.submit().expect("room");
    store.start(second).expect("start");
    store.succeed(second).expect("finish");

    let third = store.submit().expect("oldest terminal evicted");
    assert_eq!(store.state(first), None, "oldest terminal job evicted");
    assert_eq!(store.state(second), Some(State::Succeeded));
    assert_eq!(store.state(third), Some(State::Queued));
}

#[test]
fn full_retention_of_active_jobs_refuses_instead_of_dropping_them() {
    let mut store = JobStore::new(1, 1, 32);
    let active = store.submit().expect("room");
    assert_eq!(store.submit(), Err(JobError::QueueFull));
    assert_eq!(
        store.state(active),
        Some(State::Queued),
        "active job never dropped"
    );
}

#[test]
fn event_log_is_bounded_and_reports_resync() {
    let mut store = JobStore::new(4, 8, 3);
    let id = store.submit().expect("room");
    store.start(id).expect("start");
    store.progress(id, 10).expect("p10");
    store.progress(id, 20).expect("p20");
    store.progress(id, 30).expect("p30");

    assert_eq!(store.events().latest_seq(), 5);
    let err = store
        .events()
        .since(0)
        .expect_err("history beyond capacity is gone");
    assert_eq!(err.oldest_seq, 3);

    let tail = store.events().since(3).expect("cursor at oldest-1 is fine");
    assert_eq!(tail.len(), 2);
    assert_eq!(tail[0].seq, 4);
}

#[test]
fn caught_up_subscriber_receives_nothing_new() {
    let mut store = JobStore::new(4, 8, 8);
    store.submit().expect("room");
    let latest = store.events().latest_seq();
    assert_eq!(store.events().since(latest).expect("up to date"), vec![]);
}

#[test]
fn zero_limits_are_raised_to_one() {
    let mut store = JobStore::new(0, 0, 0);
    let id = store.submit().expect("one active job allowed");
    assert_eq!(store.state(id), Some(State::Queued));
    assert_eq!(store.submit(), Err(JobError::QueueFull));
}
