//! TASK 02 — Destructuring tuples and structs
//! Book: "Pattern Syntax" → Destructuring to Break Apart Values
//! Run:  cargo run --example ch19_task02_destructuring
//!
//! Patterns can pull a value APART and match its pieces at the same time.
//!
//! Tuples — match specific positions, bind the rest:
//!
//!     match point {
//!         (0, 0) => "origin",
//!         (x, 0) => "on x-axis",   // y is exactly 0, x is bound
//!         (0, y) => "on y-axis",
//!         (x, y) => "elsewhere",
//!     }
//!
//! Structs — match named fields, with literals or bindings:
//!
//!     match p {
//!         P { x: 0, y: 0 } => ...,
//!         P { x, y: 0 }    => ...,   // y must be 0, x bound to its value
//!         P { x, y }       => ...,
//!     }
//!
//! ----------------------------------------------------------------------
//! YOUR JOB:
//!   1. `describe_point(p: (i32, i32)) -> &'static str`
//!         (0, 0) -> "origin"
//!         (_, 0) -> "on x-axis"      (any x, y is 0)
//!         (0, _) -> "on y-axis"      (x is 0, any y)
//!         _      -> "elsewhere"
//!   2. `describe_struct(p: P) -> &'static str`  (P defined below)
//!         x:0, y:0 -> "origin"
//!         y:0      -> "on x-axis"
//!         x:0      -> "on y-axis"
//!         _        -> "elsewhere"

struct P {
    x: i32,
    y: i32,
}

fn describe_point(p: (i32, i32)) -> &'static str {
    todo!("match the tuple: origin, on x-axis, on y-axis, elsewhere")
}

fn describe_struct(p: P) -> &'static str {
    todo!("match P with field patterns: origin, on x-axis, on y-axis, elsewhere")
}

fn main() {
    assert_eq!(describe_point((0, 0)), "origin");
    assert_eq!(describe_point((5, 0)), "on x-axis");
    assert_eq!(describe_point((0, 9)), "on y-axis");
    assert_eq!(describe_point((3, 4)), "elsewhere");

    assert_eq!(describe_struct(P { x: 0, y: 0 }), "origin");
    assert_eq!(describe_struct(P { x: 7, y: 0 }), "on x-axis");
    assert_eq!(describe_struct(P { x: 0, y: 2 }), "on y-axis");
    assert_eq!(describe_struct(P { x: 1, y: 1 }), "elsewhere");
    println!("✓ ALL CHECKS PASSED — task02 done. Next: cargo run --example ch19_task03_guards_and_at");
}
