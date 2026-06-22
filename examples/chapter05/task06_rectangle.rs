//! TASK 06 — Example program: refactor with structs
//! Book: "An Example Program Using Structs"
//! Run:  cargo run --example task06_rectangle
//!
//! The book grows an `area` function until two loose dimensions become one
//! `Rectangle` that travels together and means something:
//!
//!     struct Rectangle { width: u32, height: u32 }
//!     fn area(r: &Rectangle) -> u32 { r.width * r.height }
//!
//! `area` takes `&Rectangle` (a BORROW): the caller keeps ownership and
//! can still use its rectangle afterward. Get used to seeing `&` here.
//!
//! `#[derive(Debug)]` lets you print a struct with `{:?}` / `{:#?}`.
//! Without it, `println!("{:?}", rect)` won't compile.
//!
//! ----------------------------------------------------------------------
//! YOUR JOB:
//!   1. Derive Debug + define `Rectangle { width: u32, height: u32 }`.
//!   2. Finish `area` taking `&Rectangle`.
//!   3. Finish `debug_string`: return `format!("{:?}", r)`.

// TODO 1: derive Debug + define Rectangle.
// #[derive(Debug)]
// struct Rectangle { ... }
#[derive(Debug)]
struct Rectangle {
    width: u32,
    height: u32,
}

fn area(r: &Rectangle) -> u32 {
    todo!("return width * height of the borrowed rectangle")
}

fn debug_string(r: &Rectangle) -> String {
    todo!("return a debug-formatted string of the rectangle using format!")
}

fn main() {
    let rect = Rectangle { width: 30, height: 50 };
    assert_eq!(area(&rect), 1500, "30 * 50 = 1500");
    // proof the borrow didn't consume rect — still usable:
    assert_eq!(area(&rect), 1500, "rect still usable after borrow");

    let small = Rectangle { width: 3, height: 4 };
    let s = debug_string(&small);
    assert!(s.contains("width"), "debug output should name the fields");
    assert!(s.contains('3') && s.contains('4'), "should show the values");

    println!("✓ ALL CHECKS PASSED — task06 done. Next: cargo run --example ch05_task07_methods");
}
