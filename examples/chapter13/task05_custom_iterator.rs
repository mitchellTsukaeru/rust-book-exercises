//! TASK 05 — Build your own iterator
//! Book: "Creating Our Own Iterators with the Iterator Trait"
//! Run:  cargo run --example ch13_task05_custom_iterator
//!
//! Implement ONE method — `next` — and you get the whole iterator toolbox
//! (`map`, `filter`, `sum`, `collect`, ...) for free:
//!
//!     impl Iterator for Counter {
//!         type Item = u32;                 // what each step yields
//!         fn next(&mut self) -> Option<Self::Item> {
//!             // return Some(value) to continue, None to stop
//!         }
//!     }
//!
//! `next` advances internal state and returns `Some(item)` until exhausted,
//! then `None` forever after. That contract is all the adapters rely on.
//!
//! ----------------------------------------------------------------------
//! YOUR JOB:
//!   Finish `next` so a `Counter { count: 0 }` yields 1, 2, 3, 4, 5 then None.
//!   HINT: if self.count < 5, increment it and return Some(self.count),
//!         otherwise return None.

struct Counter {
    count: u32,
}

impl Counter {
    fn new() -> Counter {
        Counter { count: 0 }
    }
}

impl Iterator for Counter {
    type Item = u32;

    fn next(&mut self) -> Option<Self::Item> {
        todo!("yield 1..=5 by bumping self.count, then None")
    }
}

fn main() {
    let collected: Vec<u32> = Counter::new().collect();
    assert_eq!(collected, vec![1, 2, 3, 4, 5], "yields 1 through 5");

    let total: u32 = Counter::new().sum();
    assert_eq!(total, 15, "1+2+3+4+5 — adapters work for free");

    let evens: Vec<u32> = Counter::new().filter(|x| x % 2 == 0).collect();
    assert_eq!(evens, vec![2, 4], "filter composes with your iterator");

    println!("✓ ALL CHECKS PASSED — task05 done. Chapter 13 complete! 🦀");
}
