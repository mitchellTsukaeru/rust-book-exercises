//! TASK 02 — Field init shorthand
//! Book: "Using the Field Init Shorthand"
//! Run:  cargo run --example task02_shorthand
//!
//! When a function parameter has the SAME name as a struct field, drop
//! the `field: field` repetition:
//!
//!     fn build(x: i32, y: i32) -> Point {
//!         Point { x, y }     // not `x: x, y: y`
//!     }
//!
//! ----------------------------------------------------------------------
//! YOUR JOB:
//!   Finish `new_point` using field init shorthand on purpose.

struct Point {
    x: i32,
    y: i32,
}

fn new_point(x: i32, y: i32) -> Point {
    todo!("build a Point using field init shorthand")
}

fn main() {
    let p = new_point(3, 7);
    assert_eq!(p.x, 3, "x should be 3");
    assert_eq!(p.y, 7, "y should be 7");
    println!("✓ ALL CHECKS PASSED — task02 done. Next: cargo run --example ch05_task03_update");
}
