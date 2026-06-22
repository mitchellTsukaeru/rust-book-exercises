//! TASK 01 — Unsafe Rust & raw pointers                       [WRITE THE TESTS]
//! Book: "Unsafe Rust"
//! Run:  cargo run --example ch20_task01_unsafe_raw_pointers
//!
//! `unsafe` unlocks five superpowers the borrow checker won't verify:
//!   1. dereference a raw pointer
//!   2. call an unsafe fn/method
//!   3. access/modify a mutable static
//!   4. implement an unsafe trait
//!   5. access fields of a union
//! `unsafe` does NOT turn off the borrow checker — it just lets you do
//! these five things. YOU promise they're sound; the compiler trusts you.
//!
//! Raw pointers come in two flavors:
//!
//!     let x = 5;
//!     let p: *const i32 = &x;     // raw const pointer (creating is safe)
//!     let val = unsafe { *p };    // DEREFERENCING needs an unsafe block
//!
//! The `unsafe { ... }` block is the contract boundary: everything inside
//! is your responsibility. Keep blocks small so the audit surface is tiny.
//!
//! ── NEW RULE, STARTING CH12 ───────────────────────────────────────────
//! You finished ch11 (Testing). From here on, YOU write the tests. The
//! implementation is already written — and hidden — so your job is to pin
//! down its behaviour with a test suite good enough to catch a bug.
//!
//! HOW IT'S GRADED: the harness runs your `check` against TWO hidden impls
//! of `read_via_raw` — the correct one and one with a single planted bug.
//! Your tests must PASS on the correct impl and FAIL on the buggy one. A
//! suite that passes on both tests nothing and is rejected; so is an empty one.
//!
//! ── THE CONTRACT (test against THIS, not the code) ────────────────────
//!   read_via_raw(x: i32) -> i32
//!     Makes a `*const i32` raw pointer to `x`, dereferences it inside an
//!     `unsafe` block, and returns the value read back. The round-trip is
//!     the IDENTITY function: the output equals the input EXACTLY, for every
//!     i32 — positive, negative, zero, and the extremes:
//!       read_via_raw(42)  == 42
//!       read_via_raw(-7)  == -7
//!       read_via_raw(0)   == 0
//!     The pointer is valid because `x` lives for the whole function, so the
//!     deref is sound and observes the bit pattern unchanged.
//!
//! ── YOUR JOB ──────────────────────────────────────────────────────────
//! Fill `check` with assertions covering at least:
//!   • a POSITIVE value round-trips unchanged
//!   • ZERO round-trips unchanged
//!   • a NEGATIVE value round-trips unchanged  (this is the behaviour the
//!     bug most likely breaks — don't skip the sign!)
//!   • an extreme like i32::MIN / i32::MAX round-trips unchanged
//! Always go through the `read_via_raw` parameter — never the hidden module
//! — so the same tests run against both impls.

use rust_playground::twin;

/// Signature of the function under test.
type ReadViaRaw = fn(i32) -> i32;

/// YOUR TEST SUITE. Assert on `read_via_raw`'s behaviour per the contract.
fn check(read_via_raw: ReadViaRaw) {
    todo!(
        "write assertions using `read_via_raw`, e.g.\n\
         assert_eq!(read_via_raw(42), 42);\n\
         assert_eq!(read_via_raw(0), 0);\n\
         // ...now make sure negatives and the extremes round-trip too"
    );
}

fn main() {
    twin::verify(
        "ch20_task01",
        check,
        impls::good as ReadViaRaw,
        impls::bug as ReadViaRaw,
    );
}

// ──────────────────────────────────────────────────────────────────────
// DON'T READ THIS. Write your tests from the CONTRACT above; let the
// harness tell you whether they catch the bug.
#[doc(hidden)]
mod impls {
    pub fn good(x: i32) -> i32 {
        let p: *const i32 = &x;
        unsafe { *p }
    }
    pub fn bug(x: i32) -> i32 {
        // planted bug: reads the value but returns its absolute magnitude,
        // so negatives come back with the wrong sign. Positives and zero
        // round-trip fine, hiding the defect from a sign-blind suite.
        let p: *const i32 = &x;
        let v = unsafe { *p };
        v.abs()
    }
}
