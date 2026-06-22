//! TASK 07 — Methods
//! Book: "Method Syntax" + "Methods with More Parameters"
//! Run:  cargo run --example task07_methods
//!
//! Methods live in an `impl` block and take `self` first:
//!
//!     impl Rectangle {
//!         fn area(&self) -> u32 { self.width * self.height }
//!     }
//!     let a = rect.area();        // dot syntax
//!
//! `&self`     = borrow, read-only (most common).
//! `&mut self` = borrow, may mutate fields.
//! `self`      = take ownership (rare; consumes the value).
//!
//! Methods can take MORE params, e.g. can_hold(&self, other: &Rectangle).
//!
//! ----------------------------------------------------------------------
//! YOUR JOB — fill the impl block:
//!   1. area(&self) -> u32                       — width * height.
//!   2. can_hold(&self, other: &Rectangle)->bool — true if other fits
//!         strictly inside self (both dims of self larger).
//!   3. scale(&mut self, factor: u32)            — multiply both dims in place.

#[derive(Debug)]
struct Rectangle {
    width: u32,
    height: u32,
}

impl Rectangle {
    fn area(&self) -> u32 {
        self.width * self.height
    }

    fn can_hold(&self, other: &Rectangle) -> bool {
        self.width > other.width && self.height > other.height
    }

    fn scale(&mut self, factor: u32) {
        self.width = self.width.saturating_mul(factor);
        self.height = self.height.saturating_mul(factor);
    }
}

fn main() {
    let r = Rectangle { width: 30, height: 50 };
    assert_eq!(r.area(), 1500, "30 * 50 = 1500");

    let small = Rectangle { width: 10, height: 40 };
    let wide = Rectangle { width: 60, height: 45 };
    assert!(r.can_hold(&small), "30x50 holds 10x40");
    assert!(!r.can_hold(&wide), "30x50 can't hold a wider rect");
    assert!(!small.can_hold(&r), "small can't hold big");

    let mut m = Rectangle { width: 3, height: 5 };
    m.scale(4);
    assert_eq!(m.width, 12, "3 * 4 = 12");
    assert_eq!(m.height, 20, "5 * 4 = 20");
    assert_eq!(m.area(), 240, "scaled area");

    println!("✓ ALL CHECKS PASSED — task07 done. Next: cargo run --example ch05_task08_associated");
}
