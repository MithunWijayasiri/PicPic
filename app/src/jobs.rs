//! Jobs on worker threads that run one after another, in the order given.

use std::cell::Cell;
use std::thread::JoinHandle;

/// The last job given: each one waits for the one before it.
#[derive(Default)]
pub struct Jobs(Cell<Option<JoinHandle<()>>>);

impl Jobs {
    /// Starts `job` once the one before it ended.
    pub fn run(&self, job: impl FnOnce() + Send + 'static) {
        let before = self.0.take();
        self.0.set(Some(std::thread::spawn(move || {
            // A job that panicked does not stop the next one.
            if let Some(before) = before {
                let _ = before.join();
            }
            job();
        })));
    }

    /// Returns once every job given so far ended, calling `idle` until then.
    pub fn wait(&self, mut idle: impl FnMut()) {
        let Some(last) = self.0.take() else { return };
        while !last.is_finished() {
            idle();
        }
        let _ = last.join();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{Arc, Mutex};
    use std::time::Duration;

    #[test]
    fn jobs_run_in_order_and_wait_sees_them_all() {
        let jobs = Jobs::default();
        let done = Arc::new(Mutex::new(Vec::new()));
        // The first is the slowest: side by side it would end last.
        for (n, ms) in [(1, 60), (2, 30), (3, 0)] {
            let done = done.clone();
            jobs.run(move || {
                std::thread::sleep(Duration::from_millis(ms));
                done.lock().expect("lock").push(n);
            });
        }
        jobs.wait(std::thread::yield_now);
        assert_eq!(*done.lock().expect("lock"), [1, 2, 3]);
    }

    #[test]
    fn a_panic_does_not_stop_the_next_job() {
        let jobs = Jobs::default();
        let done = Arc::new(Mutex::new(false));
        jobs.run(|| panic!("expected by the test"));
        let flag = done.clone();
        jobs.run(move || *flag.lock().expect("lock") = true);
        jobs.wait(std::thread::yield_now);
        assert!(*done.lock().expect("lock"));
    }
}
