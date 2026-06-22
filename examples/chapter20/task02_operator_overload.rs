//! TASK 02 — Operator overloading via traits                  [WRITE THE TESTS]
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
//! ── NEW RULE, STARTING CH12 ───────────────────────────────────────────
//! You finished ch11 (Testing). From here on, YOU write the tests. The
//! implementation is already written — and hidden — so your job is to pin
//! down its behaviour with a test suite good enough to catch a bug.
//!
//! HOW IT'S GRADED: the harness runs your `check` against TWO hidden impls
//! of `add` — the correct one and one with a single planted bug. Your tests
//! must PASS on the correct impl and FAIL on the buggy one. A suite that
//! passes on both tests nothing and is rejected; so is an empty one.
//!
//! ── THE CONTRACT (test against THIS, not the code) ────────────────────
//!   add(a: Point, b: Point) -> Point        // i.e. `a + b` via std::ops::Add
//!     Adds the two points COMPONENTWISE:
//!       result.x == a.x + b.x
//!       result.y == a.y + b.y
//!     Both fields are summed independently; negatives are ordinary i32
//!     addition. Adding the origin (0, 0) leaves a point unchanged.
//!
//! ── YOUR JOB ──────────────────────────────────────────────────────────
//! Fill `check` with assertions covering at least:
//!   • a plain positive sum, e.g. (1,0)+(2,3) == (3,3)
//!   • addition with negatives, e.g. (0,0)+(-5,8) == (-5,8)
//!   • a case where x and y DIFFER so a swapped/duplicated axis is caught
//!     (this is the behaviour the bug most likely breaks)
//!   • identity: adding (0,0) returns the same point
//! Always go through the `add` parameter — never the hidden module — so the
//! same tests run against both impls.

use rust_playground::twin;

/// A 2D point. Derives so the test can compare and print results.
#[derive(Debug, PartialEq, Clone, Copy)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}

/// Signature of the function under test: `a + b`, componentwise.
type Add = fn(Point, Point) -> Point;

/// YOUR TEST SUITE. Assert on `add`'s behaviour per the contract above.
fn check(add: Add) {
    todo!(
        "write assertions using `add`, e.g.\n\
         let p = |x, y| Point {{ x, y }};\n\
         assert_eq!(add(p(1, 0), p(2, 3)), p(3, 3));\n\
         assert_eq!(add(p(0, 0), p(-5, 8)), p(-5, 8));\n\
         // ...now cover an asymmetric point and the (0,0) identity"
    );
}

fn main() {
    twin::verify("ch20_task02", check, impls::good as Add, impls::bug as Add);
}

// ──────────────────────────────────────────────────────────────────────
// DON'T READ THIS. Write your tests from the CONTRACT above; let the
// harness tell you whether they catch the bug.
#[doc(hidden)]
mod impls {
    use super::Point;

    pub fn good(a: Point, b: Point) -> Point {
        // The real `impl std::ops::Add for Point`, called as a plain fn.
        use std::ops::Add;
        impl Add for Point {
            type Output = Point;
            fn add(self, other: Point) -> Point {
                Point { x: self.x + other.x, y: self.y + other.y }
            }
        }
        a + b
    }

    pub fn bug(a: Point, b: Point) -> Point {
        // planted bug: both result fields use the x sum (y axis dropped)
        Point { x: a.x + b.x, y: a.x + b.x }
    }
}
