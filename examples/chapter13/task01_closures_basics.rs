//! TASK 01 — Closures: anonymous functions that capture their environment
//! Book: "Closures: Anonymous Functions that Capture Their Environment"
//! Run:  cargo run --example ch13_task01_closures_basics
//!
//! A closure is an inline function you can store in a variable and pass
//! around. Syntax: params between pipes, body after:
//!
//!     let add_one = |x| x + 1;          // types usually inferred
//!     let add_one = |x: i32| -> i32 { x + 1 };   // fully annotated
//!     add_one(5);                       // call like a function
//!
//! The superpower vs a plain `fn`: a closure can CAPTURE variables from
//! the surrounding scope — it "closes over" them:
//!
//!     let factor = 3;
//!     let scale = |x| x * factor;       // `factor` captured from outside
//!     scale(10);                        // 30
//!
//! A function can accept any closure via a generic bound `F: Fn(i32)->i32`.
//!
//! ----------------------------------------------------------------------
//! YOUR JOB:
//!   1. `apply<F: Fn(i32) -> i32>(f: F, x: i32) -> i32`
//!         call the closure `f` on `x` and return the result. (Just `f(x)`.)
//!   2. In `main`, where marked, build a closure `times` that captures the
//!      local `factor` and multiplies its argument by it, then pass it to
//!      `apply`. HINT: let times = |n| n * factor;

fn apply<F: Fn(i32) -> i32>(f: F, x: i32) -> i32 {
    todo!("call f with x and return the result")
}

fn main() {
    // closure with no capture, passed straight in:
    assert_eq!(apply(|n| n + 1, 10), 11, "add-one closure");

    let factor = 3;
    // TODO 2: build `times` capturing `factor`, then call apply(times, 7).
    let times = todo!("a closure |n| that returns n * factor");

    assert_eq!(apply(times, 7), 21, "captured factor (3) * 7 = 21");
    println!("✓ ALL CHECKS PASSED — task01 done. Next: cargo run --example ch13_task02_fn_traits");
}
