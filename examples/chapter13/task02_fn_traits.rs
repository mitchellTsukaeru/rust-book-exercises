//! TASK 02 — The three closure traits: Fn, FnMut, FnOnce
//! Book: "Moving Captured Values Out of Closures and the Fn Traits"
//! Run:  cargo run --example ch13_task02_fn_traits
//!
//! How a closure uses its captures decides which trait(s) it implements:
//!
//!   FnOnce  — consumes captures; callable at least once. ALL closures.
//!   FnMut   — mutably borrows captures; can be called many times, mutating.
//!   Fn      — only reads captures (or none); call repeatedly, no mutation.
//!
//! A function that calls its closure MORE THAN ONCE while letting it mutate
//! state needs `F: FnMut`, and must hold it in a `mut` binding:
//!
//!     fn run_twice<F: FnMut()>(mut f: F) { f(); f(); }
//!
//! Here we count calls. We use `Cell<i32>` so the closure can mutate shared
//! state through a shared `&` capture (interior mutability) — that keeps the
//! example simple and the count observable after the calls.
//!
//! ----------------------------------------------------------------------
//! YOUR JOB:
//!   1. `call_twice<F: FnMut()>(mut f: F)`  — invoke `f` exactly twice.
//!   2. In `main`, build a closure that does `counter.set(counter.get()+1)`
//!      capturing `&counter`, and pass it to `call_twice`. HINT:
//!      let bump = || counter.set(counter.get() + 1);

use std::cell::Cell;

fn call_twice<F: FnMut()>(mut f: F) {
    todo!("call f, then call f again")
}

fn main() {
    let counter = Cell::new(0);

    // TODO 2: closure capturing &counter that increments it.
    let bump = todo!("a closure || that sets counter to counter.get() + 1");

    call_twice(bump);
    assert_eq!(counter.get(), 2, "closure ran twice, count went 0 -> 2");
    println!("✓ ALL CHECKS PASSED — task02 done. Next: cargo run --example ch13_task03_iterator_adapters");
}
