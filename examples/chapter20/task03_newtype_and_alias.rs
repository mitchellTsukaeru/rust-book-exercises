//! TASK 03 — The newtype pattern & type aliases             [WRITE THE TESTS]
//! Book: "Using the Newtype Pattern..." + "Creating Type Synonyms with Type Aliases"
//! Run:  cargo run --example ch20_task03_newtype_and_alias
//!
//! NEWTYPE = a tuple struct with one field, wrapping an existing type to
//! give it a distinct identity and its own methods:
//!
//!     struct Meters(f64);
//!     impl Meters {
//!         fn to_cm(&self) -> f64 { self.0 * 100.0 }
//!     }
//!
//! Why bother? Type safety (a `Meters` can't be mixed up with a bare f64
//! or a `Feet`), and you can add methods/traits to it. Zero runtime cost.
//!
//! TYPE ALIAS = a second NAME for an existing type (NOT a new type):
//!
//!     type Pair = (i32, i32);     // Pair and (i32,i32) are interchangeable
//!
//! Aliases just shorten long types (e.g. `Box<dyn Fn() ...>`); they give
//! no extra type safety. Newtype gives safety; alias gives brevity.
//!
//! ── NEW RULE, STARTING CH12 ───────────────────────────────────────────
//! You finished ch11 (Testing). From here on, YOU write the tests. The
//! implementation is already written — and hidden — so your job is to pin
//! down its behaviour with a test suite good enough to catch a bug.
//!
//! HOW IT'S GRADED: the harness runs your `check` against TWO hidden impls
//! of `to_cm` — the correct one and one with a single planted bug. Your
//! tests must PASS on the correct impl and FAIL on the buggy one. A suite
//! that passes on both tests nothing and is rejected; so is an empty one.
//!
//! ── THE CONTRACT (test against THIS, not the code) ────────────────────
//!   to_cm(m: f64) -> f64
//!     Interprets `m` as a length in METERS and returns the same length in
//!     CENTIMETRES. There are exactly 100 cm in a metre, so:
//!         to_cm(3.0)  == 300.0
//!         to_cm(0.5)  ==  50.0
//!         to_cm(0.0)  ==   0.0
//!         to_cm(-2.0) == -200.0   (sign is preserved — it's a plain scale)
//!     The mapping is purely multiplicative: result == m * 100.0. No rounding,
//!     no offset, no clamping.
//!
//! ── YOUR JOB ──────────────────────────────────────────────────────────
//! Fill `check` with assertions covering at least:
//!   • a whole-number metre value (e.g. 3.0 → 300.0)
//!   • a fractional value (e.g. 0.5 → 50.0)  ← distinguishes ×100 from +100
//!   • zero (0.0 → 0.0)
//!   • a NEGATIVE value (e.g. -2.0 → -200.0) — the bug most likely breaks this
//! Always go through the `to_cm` parameter — never the hidden module — so the
//! same tests run against both impls.

use rust_playground::twin;

/// Signature of the function under test: metres in, centimetres out.
type ToCm = fn(f64) -> f64;

/// YOUR TEST SUITE. Assert on `to_cm`'s behaviour per the contract above.
fn check(to_cm: ToCm) {
    todo!(
        "write assertions using `to_cm`, e.g.\n\
         assert_eq!(to_cm(3.0), 300.0);\n\
         assert_eq!(to_cm(0.5), 50.0);\n\
         // ...now cover zero and a negative value"
    );
}

fn main() {
    twin::verify("ch20_task03", check, impls::good as ToCm, impls::bug as ToCm);
}

// ──────────────────────────────────────────────────────────────────────
// DON'T READ THIS. Write your tests from the CONTRACT above; let the
// harness tell you whether they catch the bug.
#[doc(hidden)]
mod impls {
    /// Correct: a metre is 100 cm, so scale by 100.
    pub fn good(m: f64) -> f64 {
        m * 100.0
    }
    /// planted bug: uses the absolute value, so negatives lose their sign.
    pub fn bug(m: f64) -> f64 {
        m.abs() * 100.0
    }
}
