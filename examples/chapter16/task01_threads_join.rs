//! TASK 01 — Spawning threads and joining them
//! Book: "Using Threads to Run Code Simultaneously"
//! Run:  cargo run --example ch16_task01_threads_join
//!
//! `thread::spawn` runs a closure on a NEW OS thread, concurrently with
//! the rest of your code. It returns a `JoinHandle<T>`:
//!
//!     use std::thread;
//!     let handle = thread::spawn(|| {
//!         // work happening on another thread
//!         42
//!     });
//!     let result = handle.join().unwrap();   // wait for it, get its value
//!
//! Two key facts:
//!   - `handle.join()` BLOCKS until that thread finishes, and returns
//!     `Result<T>` where `T` is whatever the closure returned. Hence the
//!     `.unwrap()` to pull the value out (it errors only if the thread
//!     panicked).
//!   - A thread that outlives the data it borrows would be a bug, so the
//!     closure usually needs `move` to TAKE OWNERSHIP of what it captures:
//!         let data = vec![1, 2, 3];
//!         thread::spawn(move || data.iter().sum::<i32>());
//!
//! ----------------------------------------------------------------------
//! YOUR JOB:
//!   `parallel_sum() -> i32`
//!     - Build a list of numbers (any you like, e.g. 1..=5).
//!     - `thread::spawn` a `move` closure that sums them and RETURNS the sum.
//!     - `join().unwrap()` the handle and return that value from the function.
//!     The test expects the sum of 1 through 5 = 15, so use 1..=5.

use std::thread;

fn parallel_sum() -> i32 {
    todo!("spawn a move closure summing 1..=5, join it, return the result")
}

fn main() {
    assert_eq!(parallel_sum(), 15, "1+2+3+4+5 computed on another thread");
    // run it twice — join makes it deterministic, same answer every time
    assert_eq!(parallel_sum(), 15, "join blocks, so the result is stable");
    println!("✓ ALL CHECKS PASSED — task01 done. Next: cargo run --example ch16_task02_channels");
}
