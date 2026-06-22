//! TASK 08 — Associated functions (constructors)
//! Book: "Associated Functions"
//! Run:  cargo run --example task08_associated
//!
//! Functions in an `impl` block that DON'T take `self` are "associated
//! functions". Call them with `::` on the type, not `.` on a value. The
//! classic use is a constructor:
//!
//!     impl Rectangle {
//!         fn square(size: u32) -> Self {
//!             Self { width: size, height: size }
//!         }
//!     }
//!     let sq = Rectangle::square(3);    // :: not .
//!
//! `Self` inside an impl block aliases the type being implemented.
//! `String::from` and `Vec::new` are associated functions you've used.
//!
//! ----------------------------------------------------------------------
//! YOUR JOB — fill the impl block:
//!   1. new(width, height) -> Self  — normal constructor.
//!   2. square(size) -> Self        — equal sides.
//!   (area is provided; leave it.)

#[derive(Debug)]
struct Rectangle {
    width: u32,
    height: u32,
}

impl Rectangle {
    fn new(width: u32, height: u32) -> Self {
        todo!("construct a Rectangle from width and height")
    }

    fn square(size: u32) -> Self {
        todo!("construct a Rectangle with equal sides")
    }

    fn area(&self) -> u32 {
        self.width * self.height
    }
}

fn main() {
    let r = Rectangle::new(4, 6);
    assert_eq!(r.area(), 24, "4 * 6 = 24");

    let s = Rectangle::square(5);
    assert_eq!(s.width, 5, "square width");
    assert_eq!(s.height, 5, "square height");
    assert_eq!(s.area(), 25, "5 * 5 = 25");

    println!("✓ ALL CHECKS PASSED — task08 done. Chapter 05 complete! 🦀");
}
