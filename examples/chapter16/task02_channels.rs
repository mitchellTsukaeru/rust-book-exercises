//! TASK 02 — Message passing with channels
//! Book: "Using Message Passing to Transfer Data Between Threads"
//! Run:  cargo run --example ch16_task02_channels
//!
//! A channel is a one-way pipe between threads. `mpsc::channel()` returns
//! a (transmitter, receiver) pair — "mpsc" = multiple producer, single
//! consumer:
//!
//!     use std::sync::mpsc;
//!     let (tx, rx) = mpsc::channel();
//!     thread::spawn(move || {
//!         tx.send(1).unwrap();        // send MOVES the value down the pipe
//!         tx.send(2).unwrap();
//!     });
//!     for received in rx {            // iterates until the channel closes
//!         println!("{received}");
//!     }
//!
//! Key facts:
//!   - `tx.send(v)` returns `Result` (errors if the receiver is gone) — unwrap it.
//!   - The receiver `rx` can be iterated directly with `for x in rx`; the
//!     loop ENDS automatically when every transmitter has been dropped
//!     (so the spawned thread must own `tx` via `move` and let it drop).
//!   - `recv()` is the manual alternative: it blocks for one message.
//!
//! ----------------------------------------------------------------------
//! YOUR JOB:
//!   `collect_messages() -> Vec<i32>`
//!     - Make a channel.
//!     - Spawn a `move` thread that sends 1, then 2, then 3.
//!     - In the main thread, collect everything from `rx` into a Vec
//!       (a `for x in rx` loop pushing into a Vec, or `rx.iter().collect()`).
//!     - join the handle, then return the Vec.
//!     Order is preserved: a single sender means you get [1, 2, 3].

use std::sync::mpsc;
use std::thread;

fn collect_messages() -> Vec<i32> {
    todo!("channel, spawn a sender of 1/2/3, collect rx into a Vec, join, return it")
}

fn main() {
    assert_eq!(collect_messages(), vec![1, 2, 3], "messages arrive in send order");
    assert_eq!(collect_messages(), vec![1, 2, 3], "stable across runs");
    println!("✓ ALL CHECKS PASSED — task02 done. Next: cargo run --example ch16_task03_mutex_arc");
}
