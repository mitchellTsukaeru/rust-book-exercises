//! TASK 05 — Build your own iterator                        [WRITE THE TESTS]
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
//! ── NEW RULE, STARTING CH12 ───────────────────────────────────────────
//! You finished ch11 (Testing). From here on, YOU write the tests. The
//! implementation is already written — and hidden — so your job is to pin
//! down its behaviour with a test suite good enough to catch a bug.
//!
//! HOW IT'S GRADED: the harness runs your `check` against TWO hidden impls
//! of `counter` — the correct one and one with a single planted bug. Your
//! tests must PASS on the correct impl and FAIL on the buggy one. A suite
//! that passes on both tests nothing and is rejected; so is an empty one.
//!
//! ── THE CONTRACT (test against THIS, not the code) ────────────────────
//!   counter() -> Box<dyn Iterator<Item = u32>>
//!     Returns a fresh iterator that yields exactly 1, 2, 3, 4, 5 (in that
//!     order) and then None forever. Because it is a real `Iterator`, every
//!     adapter composes:
//!       - `.collect::<Vec<_>>()`        == vec![1, 2, 3, 4, 5]
//!       - `.sum::<u32>()`               == 15
//!       - `.filter(|x| x % 2 == 0)`     yields 2, 4
//!     Each call to `counter()` starts over from 1.
//!
//! ── YOUR JOB ──────────────────────────────────────────────────────────
//! Fill `check` with assertions covering at least:
//!   • the full sequence collects to vec![1, 2, 3, 4, 5]
//!   • the EXACT length / last element is 5 (this is the behaviour the bug
//!     most likely breaks — an off-by-one that stops a step too early/late)
//!   • `.sum()` is 15
//!   • an adapter composes — e.g. `.filter(|x| x % 2 == 0)` yields vec![2, 4]
//! Always go through the `counter` parameter — never the hidden module — so
//! the same tests run against both impls.

use rust_playground::twin;

/// Factory for the iterator under test.
type MakeCounter = fn() -> Box<dyn Iterator<Item = u32>>;

/// YOUR TEST SUITE. Assert on `counter`'s behaviour per the contract above.
fn check(counter: MakeCounter) {
    todo!(
        "write assertions using `counter`, e.g.\n\
         assert_eq!(counter().collect::<Vec<_>>(), vec![1, 2, 3, 4, 5]);\n\
         assert_eq!(counter().sum::<u32>(), 15);\n\
         // ...now pin the exact last element and an adapter"
    );
}

fn main() {
    twin::verify(
        "ch13_task05",
        check,
        impls::good as MakeCounter,
        impls::bug as MakeCounter,
    );
}

// ──────────────────────────────────────────────────────────────────────
// DON'T READ THIS. Write your tests from the CONTRACT above; let the
// harness tell you whether they catch the bug.
#[doc(hidden)]
mod impls {
    struct Counter {
        count: u32,
        limit: u32,
    }

    impl Iterator for Counter {
        type Item = u32;
        fn next(&mut self) -> Option<u32> {
            if self.count < self.limit {
                self.count += 1;
                Some(self.count)
            } else {
                None
            }
        }
    }

    pub fn good() -> Box<dyn Iterator<Item = u32>> {
        Box::new(Counter { count: 0, limit: 5 })
    }

    pub fn bug() -> Box<dyn Iterator<Item = u32>> {
        // planted bug: off-by-one — stops at 4, so it yields 1,2,3,4 only.
        Box::new(Counter { count: 0, limit: 4 })
    }
}
