//! TASK 02 — Operator overloading via traits
//! Book: "Advanced Traits" → "Default Generic Type Parameters and Operator Overloading"
//! Run:  cargo run --example ch20_task02_operator_overload
//!
//! Operators in Rust are sugar for trait methods. `a + b` calls
//! `std::ops::Add::add(a, b)`. Implement the trait and your type gains `+`:
//!
//!     use std::ops::Add;
//!     struct Point { x: i32, y: i32 }
//!     impl Add for Point {
//!         type Output = Point;          // associated type = result type
//!         fn add(self, other: Point) -> Point {
//!             Point { x: self.x + other.x, y: self.y + other.y }
//!         }
//!     }
//!
//! `type Output` is an ASSOCIATED TYPE: it names what `+` produces. Each
//! operator has its own trait (Sub, Mul, Neg, Index, ...) you can impl.
//!
//! ----------------------------------------------------------------------
//! YOUR JOB:
//!   1. Define `struct Point { x: i32, y: i32 }`. Derive Debug + PartialEq
//!      so the test can compare and print it.
//!   2. `impl std::ops::Add for Point` so `+` adds the fields componentwise.
//!      Set `type Output = Point;` and write `add`.

#[derive(Debug, PartialEq)]
struct Point {
    x: i32,
    y: i32,
}

impl std::ops::Add for Point {
    type Output = Point;
    fn add(self, other: Point) -> Point {
        todo!("add fields componentwise into a new Point")
    }
}

fn main() {
    let sum = Point { x: 1, y: 0 } + Point { x: 2, y: 3 };
    assert_eq!(sum, Point { x: 3, y: 3 }, "componentwise addition");

    let origin = Point { x: 0, y: 0 } + Point { x: -5, y: 8 };
    assert_eq!(origin, Point { x: -5, y: 8 });
    println!("✓ ALL CHECKS PASSED — task02 done. Next: cargo run --example ch20_task03_newtype_and_alias");
}
