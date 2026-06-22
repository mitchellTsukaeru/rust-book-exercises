//! TASK 02 — Trait objects with `dyn`                          [WRITE THE TESTS]
//! Book: "Using Trait Objects That Allow for Values of Different Types"
//! Run:  cargo run --example ch18_task02_trait_objects
//!
//! A trait object lets a collection hold DIFFERENT concrete types that all
//! implement the same trait. You write `Box<dyn Trait>` — a pointer plus a
//! vtable that dispatches method calls at RUNTIME (dynamic dispatch):
//!
//!     let shapes: Vec<Box<dyn Shape>> = vec![
//!         Box::new(Circle { radius: 1.0 }),
//!         Box::new(Square { side: 2.0 }),
//!     ];
//!     for s in &shapes { s.area(); }   // calls the right area() per type
//!
//! Generics vs trait objects:
//!   - Generics (`fn f<T: Shape>(x: T)`) pick ONE type per call, resolved
//!     at compile time (static dispatch, zero cost, monomorphized).
//!   - Trait objects (`&dyn Shape`, `Box<dyn Shape>`) allow a MIX of types
//!     in one collection, at the cost of a runtime vtable lookup.
//! Reach for trait objects when you need heterogeneous values together.
//!
//! ── NEW RULE, STARTING CH12 ───────────────────────────────────────────
//! You finished ch11 (Testing). From here on, YOU write the tests. The
//! implementation is already written — and hidden — so your job is to pin
//! down its behaviour with a test suite good enough to catch a bug.
//!
//! HOW IT'S GRADED: the harness runs your `check` against TWO hidden impls
//! of `total_area` — the correct one and one with a single planted bug. Your
//! tests must PASS on the correct impl and FAIL on the buggy one. A suite
//! that passes on both tests nothing and is rejected; so is an empty one.
//!
//! ── THE CONTRACT (test against THIS, not the code) ────────────────────
//!   total_area(shapes: &[Box<dyn Shape>]) -> f64
//!     Sums `.area()` over every shape in the slice, in order, and returns
//!     the total. The two concrete shapes behave as:
//!       - Circle { radius } . area() == PI * radius * radius
//!       - Square { side }   . area() == side * side
//!     An empty slice totals 0.0. Floating point: compare with a tolerance,
//!     e.g. `(got - want).abs() < 1e-9`.
//!
//! ── YOUR JOB ──────────────────────────────────────────────────────────
//! Fill `check` with assertions covering at least:
//!   • a Circle's area alone     (PI * r * r — try r != 1 so a wrong formula shows)
//!   • a Square's area alone     (side * side)
//!   • an empty slice            (must total 0.0)
//!   • a MIXED slice of several shapes summed together (Circle + Squares);
//!     use a non-unit radius so a squared-vs-not bug in the circle is caught
//! Always go through the `total_area` parameter — never the hidden module —
//! so the same tests run against both impls.

use rust_playground::twin;

pub trait Shape {
    fn area(&self) -> f64;
}

pub struct Circle {
    pub radius: f64,
}

pub struct Square {
    pub side: f64,
}

impl Shape for Circle {
    fn area(&self) -> f64 {
        std::f64::consts::PI * self.radius * self.radius
    }
}

impl Shape for Square {
    fn area(&self) -> f64 {
        self.side * self.side
    }
}

/// Signature of the function under test.
type TotalArea = fn(&[Box<dyn Shape>]) -> f64;

/// YOUR TEST SUITE. Assert on `total_area`'s behaviour per the contract above.
fn check(total_area: TotalArea) {
    todo!(
        "write assertions using `total_area`, e.g.\n\
         let one = vec![Box::new(Square {{ side: 3.0 }}) as Box<dyn Shape>];\n\
         assert!((total_area(&one) - 9.0).abs() < 1e-9);\n\
         assert_eq!(total_area(&[]), 0.0);\n\
         // ...now cover a Circle with a non-unit radius and a mixed slice"
    );
}

fn main() {
    twin::verify(
        "ch18_task02_trait_objects",
        check,
        impls::good as TotalArea,
        impls::bug as TotalArea,
    );
}

// ──────────────────────────────────────────────────────────────────────
// DON'T READ THIS. Write your tests from the CONTRACT above; let the
// harness tell you whether they catch the bug.
#[doc(hidden)]
mod impls {
    use super::Shape;

    pub fn good(shapes: &[Box<dyn Shape>]) -> f64 {
        shapes.iter().map(|s| s.area()).sum()
    }

    pub fn bug(shapes: &[Box<dyn Shape>]) -> f64 {
        // planted bug: drops the first shape (skips index 0) instead of
        // summing all of them — empty and single-Circle-first slices differ.
        shapes.iter().skip(1).map(|s| s.area()).sum()
    }
}
