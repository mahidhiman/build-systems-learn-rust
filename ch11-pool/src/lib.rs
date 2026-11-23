//! A thread pool: a fixed team of workers sharing one queue of jobs.
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};

// ANCHOR: types
/// A job is any closure that can be sent to another thread and run once.
type Job = Box<dyn FnOnce() + Send + 'static>;

pub struct ThreadPool {
    workers: Vec<Worker>,
    // Option, so that Drop can take the sender out and close the queue.
    sender: Option<Sender<Job>>,
}

struct Worker {
    id: usize,
    handle: Option<JoinHandle<()>>,
}
// ANCHOR_END: types

// ANCHOR: new
impl ThreadPool {
    /// Starts `size` worker threads. Panics if `size` is zero.
    pub fn new(size: usize) -> ThreadPool {
        assert!(size > 0, "a pool needs at least one worker");
        let (sender, receiver) = mpsc::channel::<Job>();
        // One receiver, many workers: share it behind Arc<Mutex<..>>.
        let receiver = Arc::new(Mutex::new(receiver));

        let workers = (0..size)
            .map(|id| Worker::start(id, Arc::clone(&receiver)))
            .collect();
        ThreadPool {
            workers,
            sender: Some(sender),
        }
    }

    /// Puts a job on the queue. Some idle worker will pick it up.
    pub fn execute<F>(&self, job: F)
    where
        F: FnOnce() + Send + 'static,
    {
        let sender = self.sender.as_ref().expect("the pool is shut down");
        sender.send(Box::new(job)).expect("all workers have died");
    }

    pub fn size(&self) -> usize {
        self.workers.len()
    }
}
// ANCHOR_END: new

// ANCHOR: worker
impl Worker {
    fn start(id: usize, receiver: Arc<Mutex<Receiver<Job>>>) -> Worker {
        let handle = thread::Builder::new()
            .name(format!("worker-{id}"))
            .spawn(move || {
                loop {
                    // Hold the lock only while waiting for a job,
                    // never while running one.
                    let message = receiver.lock().unwrap().recv();
                    match message {
                        Ok(job) => job(),
                        Err(_) => break, // queue closed: time to go home
                    }
                }
            })
            .expect("the OS refused to start a thread");
        Worker {
            id,
            handle: Some(handle),
        }
    }
}
// ANCHOR_END: worker

// ANCHOR: drop
impl Drop for ThreadPool {
    /// Graceful shutdown: finish every queued job, then stop.
    fn drop(&mut self) {
        // Dropping the sender closes the channel. Workers finish the
        // jobs still in the queue, then see Err and leave their loops.
        drop(self.sender.take());
        for worker in &mut self.workers {
            if let Some(handle) = worker.handle.take()
                && handle.join().is_err()
            {
                eprintln!("worker {} panicked", worker.id);
            }
        }
    }
}
// ANCHOR_END: drop

// ANCHOR: tests
#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::time::{Duration, Instant};

    #[test]
    fn runs_every_job_before_shutdown() {
        let done = Arc::new(AtomicUsize::new(0));
        {
            let pool = ThreadPool::new(4);
            for _ in 0..100 {
                let done = Arc::clone(&done);
                pool.execute(move || {
                    done.fetch_add(1, Ordering::SeqCst);
                });
            }
        } // the pool drops here and waits for all 100 jobs
        assert_eq!(done.load(Ordering::SeqCst), 100);
    }

    #[test]
    fn jobs_really_run_at_the_same_time() {
        let start = Instant::now();
        {
            let pool = ThreadPool::new(4);
            for _ in 0..4 {
                pool.execute(|| {
                    thread::sleep(Duration::from_millis(200))
                });
            }
        }
        // One after another would take 800 ms. Side by side: about 200.
        assert!(start.elapsed() < Duration::from_millis(600));
    }

    #[test]
    #[should_panic]
    fn zero_workers_is_refused() {
        ThreadPool::new(0);
    }
}
// ANCHOR_END: tests
