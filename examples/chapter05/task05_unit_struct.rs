//! TASK 05 — Unit-like structs
//! Book: "Unit-Like Structs Without Any Fields"
//! Run:  cargo run --example task05_unit_struct
//!
//! A struct with NO fields:
//!
//!     struct AlwaysEqual;
//!     let subject = AlwaysEqual;
//!
//! Useful when you want a type to hang behavior (a trait) on but it
//! carries no data. You'll meet these more once traits arrive (ch10).
//!
//! ----------------------------------------------------------------------
//! YOUR JOB:
//!   1. Define a unit struct `Marker`.
//!   2. Finish `make_marker` to return one.

// TODO 1: define unit struct `Marker` here.
// struct Marker;
struct Marker;

fn make_marker() -> Marker {
    todo!("return a Marker value")
}

fn main() {
    let _m = make_marker(); // no data to assert; compiling + returning = win
    println!("✓ ALL CHECKS PASSED — task05 done. Next: cargo run --example ch05_task06_rectangle");
}
