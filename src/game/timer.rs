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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn elapsed_while_running() {
        let t0 = Instant::now();
        let sw = Stopwatch::started_at(t0);
        assert!(sw.is_running());
        assert_eq!(
            sw.elapsed(t0 + Duration::from_secs(5)),
            Duration::from_secs(5)
        );
    }

    #[test]
    fn pause_resume_continues() {
        let t0 = Instant::now();
        let mut sw = Stopwatch::started_at(t0);

        sw.pause(t0 + Duration::from_secs(5));
        assert!(!sw.is_running());
        assert_eq!(
            sw.elapsed(t0 + Duration::from_secs(20)),
            Duration::from_secs(5)
        );

        sw.resume(t0 + Duration::from_secs(10));
        assert!(sw.is_running());
        assert_eq!(
            sw.elapsed(t0 + Duration::from_secs(13)),
            Duration::from_secs(8)
        );
    }

    #[test]
    fn double_pause_resume() {
        let t0 = Instant::now();
        let mut sw = Stopwatch::started_at(t0);

        sw.resume(t0 + Duration::from_secs(3)); //nu resetam startul 
        assert_eq!(
            sw.elapsed(t0 + Duration::from_secs(5)),
            Duration::from_secs(5)
        );

        sw.pause(t0 + Duration::from_secs(5)); //pauza dubla nu adauga timp
        sw.pause(t0 + Duration::from_secs(7));
        assert_eq!(
            sw.elapsed(t0 + Duration::from_secs(10)),
            Duration::from_secs(5)
        );
    }
}
