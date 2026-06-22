//! TASK 01 — CAPSTONE: a ThreadPool (the heart of the final project)
//! Book: Ch21 "Final Project: Building a Multithreaded Web Server"
//! Run:  cargo run --example ch21_task01_thread_pool
//!
//! The book's final project is a web server that handles each request on a
//! worker thread instead of one-at-a-time. The reusable core of that is a
//! `ThreadPool`: a fixed set of threads that pull jobs off a shared queue.
//! This exercise builds (and auto-checks) that core. To wrap a real TCP
//! server around it, see GUIDE.md next to this file.
//!
//! DESIGN (how the pieces fit):
//!
//!   ┌───────────┐  send(job)   ┌──────────────────────────────┐
//!   │ThreadPool │ ───────────▶ │ mpsc channel (Sender→Receiver)│
//!   │  .execute │              └──────────────────────────────┘
//!   └───────────┘                         │  Receiver shared by
//!                                          ▼  Arc<Mutex<Receiver>>
//!                         Worker 0   Worker 1   Worker 2  ... (threads)
//!                         each loops: lock → recv a job → run it → repeat
//!
//!   - A job is type-erased work:  Box<dyn FnOnce() + Send + 'static>.
//!       FnOnce  : runs once.   Send: movable to another thread.
//!       'static : owns its data (no dangling borrows).   Box: heap, sized.
//!   - One mpsc channel carries jobs. ONE Sender lives in the pool; the
//!     single Receiver is shared by every worker. A Receiver can't be
//!     cloned, so we wrap it:
//!       Arc<...>   : multiple owners (each worker holds a clone of the Arc).
//!       Mutex<...> : only one worker locks & takes a job at a time.
//!   - Each worker `loop`s: lock the receiver, `recv()` a job, run it. We
//!     match on `recv()` and `break` on `Err` so workers exit cleanly once
//!     the Sender is dropped (channel closed) — no panic on shutdown.
//!
//!   GRACEFUL SHUTDOWN (book's full version, covered in GUIDE.md): store the
//!   sender as `Option<Sender<Job>>` and give `ThreadPool` a `Drop` impl
//!   that (1) drops the sender to close the channel, then (2) `join`s every
//!   worker thread so in-flight requests finish. This exercise instead
//!   proves completion by collecting all results over a channel (below), so
//!   `main` ends deterministically without a Drop join.
//!
//! ----------------------------------------------------------------------
//! YOUR JOB — fill the three `todo!` bodies:
//!   1. `ThreadPool::new`: make an mpsc channel, wrap the Receiver in
//!        Arc<Mutex<...>>, spawn `size` Workers (each gets an Arc::clone of
//!        the receiver), return the pool holding the workers + Sender.
//!   2. `ThreadPool::execute`: Box the closure into a Job and send it.
//!   3. `Worker::new`: spawn a thread that loops — lock the receiver, call
//!        recv(), and on Ok(job) run `job()`, on Err(_) break the loop.

use std::sync::{Arc, Mutex, mpsc};
use std::sync::mpsc::Receiver;
use std::thread;

type Job = Box<dyn FnOnce() + Send + 'static>;

struct Worker {
    id: usize,
    thread: thread::JoinHandle<()>,
}

impl Worker {
    fn new(id: usize, receiver: Arc<Mutex<Receiver<Job>>>) -> Worker {
        todo!("spawn a thread that loops: lock receiver, recv a job, run it on Ok and break on Err; return Worker holding id and the JoinHandle")
    }
}

struct ThreadPool {
    workers: Vec<Worker>,
    sender: mpsc::Sender<Job>,
}

impl ThreadPool {
    fn new(size: usize) -> ThreadPool {
        assert!(size > 0, "a pool needs at least one thread");
        todo!("create the channel, wrap the Receiver in Arc<Mutex<...>>, spawn size Workers each with an Arc::clone of the receiver, return the pool")
    }

    fn execute<F>(&self, f: F)
    where
        F: FnOnce() + Send + 'static,
    {
        todo!("box f into a Job and send it down the channel")
    }
}

fn main() {
    let pool = ThreadPool::new(4);

    // Submit N jobs. Each sends its result back over a results channel.
    // We recv exactly N results, so main blocks until every job has run —
    // deterministic, no matter which worker handled which job.
    let n: i32 = 20;
    let (tx, rx) = mpsc::channel();
    for i in 0..n {
        let tx = tx.clone();
        pool.execute(move || {
            tx.send(i * 2).unwrap();
        });
    }
    drop(tx); // drop our extra Sender; only the per-job clones remain

    let mut sum = 0;
    for _ in 0..n {
        sum += rx.recv().expect("every submitted job should produce a result");
    }

    let expected: i32 = (0..n).map(|i| i * 2).sum();
    assert_eq!(sum, expected, "all {n} jobs ran exactly once across the pool");

    // Touch a worker field so it isn't dead code, proving construction.
    assert_eq!(pool.workers.len(), 4, "pool spawned 4 workers");
    assert!(pool.workers.iter().all(|w| w.id < 4), "worker ids are 0..4");

    println!("✓ ALL CHECKS PASSED — task01 done. Chapter 21 + the book complete! 🦀🎉");
}
