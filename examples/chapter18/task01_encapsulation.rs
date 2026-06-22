//! TASK 01 — Encapsulation with private fields
//! Book: "Characteristics of Object-Oriented Languages" (Encapsulation)
//! Run:  cargo run --example ch18_task01_encapsulation
//!
//! Encapsulation means hiding implementation details behind a public API.
//! In Rust, items are PRIVATE by default — fields are only reachable from
//! inside the module unless marked `pub`. So a struct can keep an internal
//! invariant safe by exposing methods instead of raw fields:
//!
//!     pub struct AveragedCollection {
//!         list: Vec<i32>,   // private — outsiders cannot touch it
//!         average: f64,     // private — kept in sync by us
//!     }
//!
//! Because `list` and `average` are private, callers MUST go through our
//! methods. That lets us guarantee `average` always matches `list` — we
//! recompute it on every change. If the fields were public, anyone could
//! desync them.
//!
//! ----------------------------------------------------------------------
//! YOUR JOB:
//!   1. `add(&mut self, value: i32)`
//!         push `value` onto `self.list`, then refresh the cached average.
//!   2. `update_average(&mut self)`  (private helper)
//!         set `self.average` to the mean of `self.list`.
//!         If the list is empty, the average is 0.0.
//!         HINT: sum the items as i32, cast to f64, divide by the length.
//!   3. `average(&self) -> f64`
//!         just return the cached `self.average` (do NOT recompute here —
//!         that is the whole point of caching it on write).

pub struct AveragedCollection {
    list: Vec<i32>,
    average: f64,
}

impl AveragedCollection {
    pub fn new() -> Self {
        AveragedCollection { list: Vec::new(), average: 0.0 }
    }

    pub fn add(&mut self, value: i32) {
        todo!("push value onto self.list, then call self.update_average()")
    }

    fn update_average(&mut self) {
        todo!("set self.average to the mean of self.list, or 0.0 when empty")
    }

    pub fn average(&self) -> f64 {
        todo!("return the cached self.average without recomputing")
    }
}

fn main() {
    let mut c = AveragedCollection::new();
    assert_eq!(c.average(), 0.0, "empty collection averages 0.0");

    c.add(10);
    assert_eq!(c.average(), 10.0, "one item: average is that item");

    c.add(20);
    assert_eq!(c.average(), 15.0, "two items: (10 + 20) / 2 = 15.0");

    c.add(30);
    assert_eq!(c.average(), 20.0, "three items: (10 + 20 + 30) / 3 = 20.0");

    println!("✓ ALL CHECKS PASSED — task01 done. Next: cargo run --example ch18_task02_trait_objects");
}
