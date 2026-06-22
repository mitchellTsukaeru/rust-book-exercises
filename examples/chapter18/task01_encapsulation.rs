//! TASK 01 — Encapsulation with private fields                [WRITE THE TESTS]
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
//! ── NEW RULE, STARTING CH12 ───────────────────────────────────────────
//! You finished ch11 (Testing). From here on, YOU write the tests. The
//! implementation is already written — and hidden — so your job is to pin
//! down its behaviour with a test suite good enough to catch a bug.
//!
//! HOW IT'S GRADED: the harness runs your `check` against TWO hidden impls
//! of the function under test — the correct one and one with a single
//! planted bug. Your tests must PASS on the correct impl and FAIL on the
//! buggy one. A suite that passes on both tests nothing and is rejected; so
//! is an empty one.
//!
//! ── THE CONTRACT (test against THIS, not the code) ────────────────────
//!   averages(values: &[i32]) -> Vec<f64>
//!     Builds an `AveragedCollection`, then `add`s each value in `values`
//!     one at a time. Returns the cached `average()` AFTER EACH add, in
//!     order — so `averages(&[10, 20, 30])` has length 3.
//!     The average is the true arithmetic mean (sum as i32, cast to f64,
//!     divided by the count) — NOT integer-truncated:
//!       - [10]          → [10.0]
//!       - [10, 20]      → [10.0, 15.0]
//!       - [10, 20, 30]  → [10.0, 15.0, 20.0]
//!       - [1, 2]        → [1.0, 1.5]   (NOT 1.0 — the .5 must survive)
//!     An empty input → empty Vec (a fresh collection averages 0.0, but no
//!     adds happen so nothing is recorded).
//!
//! ── YOUR JOB ──────────────────────────────────────────────────────────
//! Fill `check` with assertions covering at least:
//!   • a single add (average equals that one item)
//!   • two/three adds, checking the running average after EACH
//!   • a case whose mean is FRACTIONAL, e.g. [1, 2] → [1.0, 1.5]
//!     (this is the behaviour the bug most likely breaks)
//!   • the empty slice → empty Vec
//! Always go through the `averages` parameter — never the hidden module —
//! so the same tests run against both impls.

use rust_playground::twin;

/// Signature of the function under test: add each value, recording the
/// cached average after every add.
type Averages = fn(&[i32]) -> Vec<f64>;

/// YOUR TEST SUITE. Assert on `averages`'s behaviour per the contract above.
fn check(averages: Averages) {
    todo!(
        "write assertions using `averages`, e.g.\n\
         assert_eq!(averages(&[10]), vec![10.0]);\n\
         assert_eq!(averages(&[10, 20]), vec![10.0, 15.0]);\n\
         assert_eq!(averages(&[]), Vec::<f64>::new());\n\
         // ...now cover a fractional mean like [1, 2] -> [1.0, 1.5]"
    );
}

fn main() {
    twin::verify("ch18_task01", check, impls::good as Averages, impls::bug as Averages);
}

// ──────────────────────────────────────────────────────────────────────
// DON'T READ THIS. Write your tests from the CONTRACT above; let the
// harness tell you whether they catch the bug.
#[doc(hidden)]
mod impls {
    struct AveragedCollection {
        list: Vec<i32>,
        average: f64,
    }
    impl AveragedCollection {
        fn new() -> Self {
            AveragedCollection { list: Vec::new(), average: 0.0 }
        }
        fn add(&mut self, value: i32) {
            self.list.push(value);
        }
        fn average(&self) -> f64 {
            self.average
        }
        fn update_average_good(&mut self) {
            if self.list.is_empty() {
                self.average = 0.0;
            } else {
                let sum: i32 = self.list.iter().sum();
                self.average = sum as f64 / self.list.len() as f64;
            }
        }
        // planted bug: integer division BEFORE the cast to f64, so any
        // fractional mean is truncated (e.g. [1, 2] -> 1.0 not 1.5).
        fn update_average_bug(&mut self) {
            if self.list.is_empty() {
                self.average = 0.0;
            } else {
                let sum: i32 = self.list.iter().sum();
                self.average = (sum / self.list.len() as i32) as f64;
            }
        }
    }

    pub fn good(values: &[i32]) -> Vec<f64> {
        let mut c = AveragedCollection::new();
        let mut out = Vec::new();
        for &v in values {
            c.add(v);
            c.update_average_good();
            out.push(c.average());
        }
        out
    }

    pub fn bug(values: &[i32]) -> Vec<f64> {
        let mut c = AveragedCollection::new();
        let mut out = Vec::new();
        for &v in values {
            c.add(v);
            c.update_average_bug();
            out.push(c.average());
        }
        out
    }
}
