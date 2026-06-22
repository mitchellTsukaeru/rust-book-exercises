//! TASK 03 — Shared state: Mutex + Arc
//! Book: "Shared-State Concurrency"
//! Run:  cargo run --example ch16_task03_mutex_arc
//!
//! Channels move ownership around. Sometimes instead you want MANY threads
//! to touch ONE piece of data. Two pieces make that safe:
//!
//!   - `Mutex<T>` (mutual exclusion): only one thread holds the lock at a
//!     time. `.lock().unwrap()` returns a guard that derefs to the data;
//!     the lock releases when the guard drops (end of scope).
//!         let m = Mutex::new(0);
//!         { let mut n = m.lock().unwrap(); *n += 1; }   // lock freed here
//!
//!   - `Arc<T>` (atomically reference-counted): lets MULTIPLE threads OWN
//!     the same value. `Rc` isn't thread-safe, so across threads you need
//!     `Arc`. `Arc::clone(&a)` is cheap — it bumps a counter, no deep copy.
//!
//! Combined, `Arc<Mutex<T>>` is the standard "shared mutable state" tool:
//!     let data = Arc::new(Mutex::new(0));
//!     let d = Arc::clone(&data);
//!     thread::spawn(move || { *d.lock().unwrap() += 1; });
//!
//! ----------------------------------------------------------------------
//! YOUR JOB:
//!   `counter(threads: usize, per: usize) -> usize`
//!     - Make an `Arc<Mutex<usize>>` starting at 0.
//!     - Spawn `threads` threads. Each clones the Arc (move it in) and, in
//!       a loop `per` times, locks the mutex and adds 1.
//!     - Push each JoinHandle into a Vec; after spawning, join them all.
//!     - Lock once more and return the final total.
//!     With locking, the result is exactly threads * per — no lost updates.

use std::sync::{Arc, Mutex};
use std::thread;

fn counter(threads: usize, per: usize) -> usize {
    todo!("Arc<Mutex<usize>>, spawn threads each adding 1 per times, join all, return total")
}

fn main() {
    assert_eq!(counter(10, 100), 1000, "10 threads * 100 increments, no races");
    assert_eq!(counter(4, 0), 0, "zero increments per thread = 0");
    assert_eq!(counter(0, 100), 0, "zero threads = 0");
    assert_eq!(counter(1, 1), 1, "single increment");
    println!("✓ ALL CHECKS PASSED — task03 done. Chapter 16 complete! 🦀");
}
