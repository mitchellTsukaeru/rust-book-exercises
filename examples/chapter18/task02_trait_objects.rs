//! TASK 02 — Trait objects with `dyn`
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
//! ----------------------------------------------------------------------
//! YOUR JOB:
//!   1. Implement `Shape for Circle`: area = PI * radius * radius.
//!         Use `std::f64::consts::PI`.
//!   2. Implement `Shape for Square`: area = side * side.
//!   3. `total_area(shapes: &[Box<dyn Shape>]) -> f64`
//!         sum the area of every shape in the slice.
//!         HINT: iterate the slice and add up each `.area()`.

trait Shape {
    fn area(&self) -> f64;
}

struct Circle {
    radius: f64,
}

struct Square {
    side: f64,
}

impl Shape for Circle {
    fn area(&self) -> f64 {
        todo!("return PI times radius squared, using std::f64::consts::PI")
    }
}

impl Shape for Square {
    fn area(&self) -> f64 {
        todo!("return side times side")
    }
}

fn total_area(shapes: &[Box<dyn Shape>]) -> f64 {
    todo!("sum the area of each shape in the slice")
}

fn main() {
    let unit_circle = Circle { radius: 1.0 };
    assert!((unit_circle.area() - std::f64::consts::PI).abs() < 1e-9, "unit circle area is PI");

    let two_square = Square { side: 2.0 };
    assert_eq!(two_square.area(), 4.0, "2x2 square area is 4.0");

    let shapes: Vec<Box<dyn Shape>> = vec![
        Box::new(Circle { radius: 1.0 }),
        Box::new(Square { side: 2.0 }),
        Box::new(Square { side: 3.0 }),
    ];
    // PI + 4 + 9
    let expected = std::f64::consts::PI + 4.0 + 9.0;
    assert!((total_area(&shapes) - expected).abs() < 1e-9, "mixed shapes total: PI + 4 + 9");

    assert_eq!(total_area(&[]), 0.0, "no shapes total 0.0");

    println!("✓ ALL CHECKS PASSED — task02 done. Next: cargo run --example ch18_task03_state_pattern");
}
