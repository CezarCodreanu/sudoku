use std::time::{Duration, Instant};

#[derive(Debug, Clone)]
pub struct Stopwatch {
    accumulated: Duration,
    running_since: Option<Instant>,
}

impl Stopwatch {
    #[must_use]
    pub fn started_at(now: Instant) -> Self {
        //cronometru pornit "now"
        Self {
            accumulated: Duration::ZERO,
            running_since: Some(now),
        }
    }

    pub fn pause(&mut self, now: Instant) {
        if let Some(start) = self.running_since.take() {
            self.accumulated += now.saturating_duration_since(start);
        }
    }

    pub fn resume(&mut self, now: Instant) {
        if self.running_since.is_none() {
            self.running_since = Some(now);
        }
    }

    #[must_use]
    pub fn is_running(&self) -> bool {
        self.running_since.is_some()
    }

    #[must_use]
    pub fn elapsed(&self, now: Instant) -> Duration {
        //timp total - pauza
        let active = self
            .running_since
            .map_or(Duration::ZERO, |start| now.saturating_duration_since(start));
        self.accumulated + active
    }
}
