//! CORE-01 slice: job state machine with bounded retention and a bounded event log.
//!
//! Pure in-memory logic. Durable storage, OS work and real cancellation are later adapters.
//! Limits are explicit: active jobs, retained jobs and retained events are all bounded.

use std::collections::{BTreeMap, VecDeque};
use std::fmt;

pub type JobId = u64;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    Queued,
    Running { progress: u8 },
    Succeeded,
    Failed,
    Cancelled,
}

impl State {
    pub fn is_terminal(self) -> bool {
        matches!(self, Self::Succeeded | Self::Failed | Self::Cancelled)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EventKind {
    Queued,
    Started,
    Progress(u8),
    Finished(State),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Event {
    pub seq: u64,
    pub job: JobId,
    pub kind: EventKind,
}

/// The cursor is older than the oldest retained event, so the subscriber must resync.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Resync {
    pub oldest_seq: u64,
}

#[derive(Debug)]
pub struct EventLog {
    capacity: usize,
    next_seq: u64,
    entries: VecDeque<Event>,
}

impl EventLog {
    pub fn new(capacity: usize) -> Self {
        Self {
            capacity: capacity.max(1),
            next_seq: 1,
            entries: VecDeque::new(),
        }
    }

    fn push(&mut self, job: JobId, kind: EventKind) {
        let event = Event {
            seq: self.next_seq,
            job,
            kind,
        };
        self.next_seq += 1;
        if self.entries.len() == self.capacity {
            self.entries.pop_front();
        }
        self.entries.push_back(event);
    }

    /// Events after `after` (the last sequence the subscriber saw; 0 means none).
    pub fn since(&self, after: u64) -> Result<Vec<Event>, Resync> {
        let oldest = self
            .entries
            .front()
            .map_or(self.next_seq, |event| event.seq);
        if after.saturating_add(1) < oldest {
            return Err(Resync { oldest_seq: oldest });
        }
        Ok(self
            .entries
            .iter()
            .filter(|event| event.seq > after)
            .copied()
            .collect())
    }

    pub fn latest_seq(&self) -> u64 {
        self.next_seq - 1
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum JobError {
    QueueFull,
    UnknownJob(JobId),
    InvalidTransition { from: State, action: &'static str },
    ProgressOutOfRange(u8),
    ProgressRegressed { from: u8, to: u8 },
}

impl fmt::Display for JobError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::QueueFull => f.write_str("job queue is full"),
            Self::UnknownJob(id) => write!(f, "unknown job {id}"),
            Self::InvalidTransition { from, action } => {
                write!(f, "cannot {action} a job in state {from:?}")
            }
            Self::ProgressOutOfRange(value) => write!(f, "progress {value} exceeds 100"),
            Self::ProgressRegressed { from, to } => {
                write!(f, "progress cannot decrease from {from} to {to}")
            }
        }
    }
}

impl std::error::Error for JobError {}

#[derive(Debug)]
pub struct JobStore {
    max_active: usize,
    max_retained: usize,
    next_id: JobId,
    jobs: BTreeMap<JobId, State>,
    events: EventLog,
}

impl JobStore {
    /// Limits are raised to at least one, and retained jobs to at least the active limit.
    pub fn new(max_active: usize, max_retained: usize, event_capacity: usize) -> Self {
        let max_active = max_active.max(1);
        Self {
            max_active,
            max_retained: max_retained.max(max_active),
            next_id: 1,
            jobs: BTreeMap::new(),
            events: EventLog::new(event_capacity),
        }
    }

    pub fn submit(&mut self) -> Result<JobId, JobError> {
        if self.active_count() >= self.max_active {
            return Err(JobError::QueueFull);
        }
        if self.jobs.len() >= self.max_retained {
            let oldest_terminal = self
                .jobs
                .iter()
                .find(|(_, state)| state.is_terminal())
                .map(|(id, _)| *id)
                .ok_or(JobError::QueueFull)?;
            self.jobs.remove(&oldest_terminal);
        }
        let id = self.next_id;
        self.next_id = self.next_id.checked_add(1).ok_or(JobError::QueueFull)?;
        self.jobs.insert(id, State::Queued);
        self.events.push(id, EventKind::Queued);
        Ok(id)
    }

    pub fn start(&mut self, id: JobId) -> Result<(), JobError> {
        match self.current(id)? {
            State::Queued => {
                self.set(id, State::Running { progress: 0 });
                self.events.push(id, EventKind::Started);
                Ok(())
            }
            from => Err(JobError::InvalidTransition {
                from,
                action: "start",
            }),
        }
    }

    /// Progress is bounded to 0..=100 and never decreases. Repeats are accepted silently.
    pub fn progress(&mut self, id: JobId, value: u8) -> Result<(), JobError> {
        if value > 100 {
            return Err(JobError::ProgressOutOfRange(value));
        }
        match self.current(id)? {
            State::Running { progress } => {
                if value < progress {
                    return Err(JobError::ProgressRegressed {
                        from: progress,
                        to: value,
                    });
                }
                if value > progress {
                    self.set(id, State::Running { progress: value });
                    self.events.push(id, EventKind::Progress(value));
                }
                Ok(())
            }
            from => Err(JobError::InvalidTransition {
                from,
                action: "progress",
            }),
        }
    }

    pub fn succeed(&mut self, id: JobId) -> Result<(), JobError> {
        self.finish(id, State::Succeeded, "succeed")
    }

    pub fn fail(&mut self, id: JobId) -> Result<(), JobError> {
        self.finish(id, State::Failed, "fail")
    }

    /// Cancels a queued or running job. Terminal jobs are never changed.
    pub fn cancel(&mut self, id: JobId) -> Result<(), JobError> {
        match self.current(id)? {
            State::Queued | State::Running { .. } => self.finish(id, State::Cancelled, "cancel"),
            from => Err(JobError::InvalidTransition {
                from,
                action: "cancel",
            }),
        }
    }

    pub fn state(&self, id: JobId) -> Option<State> {
        self.jobs.get(&id).copied()
    }

    pub fn events(&self) -> &EventLog {
        &self.events
    }

    fn finish(&mut self, id: JobId, outcome: State, action: &'static str) -> Result<(), JobError> {
        let from = self.current(id)?;
        let allowed = match outcome {
            State::Cancelled => matches!(from, State::Queued | State::Running { .. }),
            _ => matches!(from, State::Running { .. }),
        };
        if !allowed {
            return Err(JobError::InvalidTransition { from, action });
        }
        self.set(id, outcome);
        self.events.push(id, EventKind::Finished(outcome));
        Ok(())
    }

    fn current(&self, id: JobId) -> Result<State, JobError> {
        self.jobs.get(&id).copied().ok_or(JobError::UnknownJob(id))
    }

    fn set(&mut self, id: JobId, state: State) {
        self.jobs.insert(id, state);
    }

    fn active_count(&self) -> usize {
        self.jobs
            .values()
            .filter(|state| !state.is_terminal())
            .count()
    }
}
