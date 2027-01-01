//! A queue of timed callbacks. Pure: the caller supplies the time.

/// Identifies a scheduled entry.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[doc(hidden)]
#[allow(missing_docs)]
pub struct TimerId(u64);

/// Entries come out in due order, then in the order they were added.
#[derive(Debug)]
#[doc(hidden)]
#[allow(missing_docs)]
pub struct Queue<T> {
    entries: Vec<(TimerId, f64, T)>,
    next: u64,
}

impl<T> Queue<T> {
    pub const fn new() -> Self {
        Self {
            entries: Vec::new(),
            next: 0,
        }
    }

    /// Adds an entry due at `at` milliseconds.
    pub fn schedule(&mut self, at: f64, entry: T) -> TimerId {
        self.next += 1;
        let id = TimerId(self.next);
        self.entries.push((id, at, entry));
        id
    }

    /// Removes an entry. Harmless once it has come due.
    pub fn cancel(&mut self, id: TimerId) {
        self.entries.retain(|(entry, ..)| *entry != id);
    }

    /// The earliest entry that is due. Take one at a time: running it may cancel or add others.
    pub fn take_due(&mut self, now: f64) -> Option<T> {
        let next = self
            .entries
            .iter()
            .enumerate()
            .filter(|(_, (_, at, _))| *at <= now)
            .min_by(|a, b| a.1.1.total_cmp(&b.1.1))?
            .0;
        Some(self.entries.remove(next).2)
    }

    /// When the earliest entry is due.
    pub fn next_at(&self) -> Option<f64> {
        self.entries
            .iter()
            .map(|(_, at, _)| *at)
            .min_by(f64::total_cmp)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Upstream's `motion-clock.test.ts`. Freezing the clock has no counterpart here: the parity
    /// harness replaces the browser's own clock instead.
    #[test]
    fn cancels_superseded_targets_and_runs_nested_beats_in_order() {
        let mut queue = Queue::new();
        let stale = queue.schedule(100.0 + 20.0, "stale B");
        queue.cancel(stale);
        queue.schedule(100.0 + 20.0, "C gather");
        let mut calls = Vec::new();
        for now in [119.0, 120.0, 130.0] {
            calls.push(format!("morph:{now}"));
            while let Some(entry) = queue.take_due(now) {
                calls.push(entry.to_string());
                if entry == "C gather" {
                    queue.schedule(now + 10.0, "C land");
                }
            }
        }
        assert_eq!(
            calls,
            ["morph:119", "morph:120", "C gather", "morph:130", "C land"]
        );
        assert_eq!(queue.next_at(), None);
    }

    #[test]
    fn earlier_deadlines_run_first() {
        let mut queue = Queue::new();
        queue.schedule(30.0, "late");
        queue.schedule(10.0, "early");
        queue.schedule(10.0, "early, added second");
        assert_eq!(queue.next_at(), Some(10.0));
        let order: Vec<_> = std::iter::from_fn(|| queue.take_due(50.0)).collect();
        assert_eq!(order, ["early", "early, added second", "late"]);
    }
}
