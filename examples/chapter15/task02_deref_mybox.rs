//! TASK 02 — Deref: make your own type behave like a pointer   [WRITE THE TESTS]
//! Book: "Treating Smart Pointers Like Regular References with Deref"
//! Run:  cargo run --example ch15_task02_deref_mybox
//!
//! The `*` operator is powered by the `Deref` trait. Implement it and your
//! own wrapper type can be dereferenced like a real reference. The book
//! builds a stripped-down Box called `MyBox`:
//!
//!     use std::ops::Deref;
//!     struct MyBox<T>(T);
//!     impl<T> Deref for MyBox<T> {
//!         type Target = T;
//!         fn deref(&self) -> &T { &self.0 }   // return a ref to the inner value
//!     }
//!
//! Now `*MyBox::new(5)` evaluates to `5`. Bonus: DEREF COERCION means a
//! `&MyBox<String>` is automatically usable where `&str` is expected —
//! the compiler chains deref calls for you, so functions taking `&T`
//! accept `&MyBox<T>` with no fuss.
//!
//! ── NEW RULE, STARTING CH12 ───────────────────────────────────────────
//! You finished ch11 (Testing). From here on, YOU write the tests. The
//! implementation is already written — and hidden — so your job is to pin
//! down its behaviour with a test suite good enough to catch a bug.
//!
//! HOW IT'S GRADED: the harness runs your `check` against TWO hidden impls
//! of `greet` — the correct one and one with a single planted bug. Your
//! tests must PASS on the correct impl and FAIL on the buggy one. A suite
//! that passes on both tests nothing and is rejected; so is an empty one.
//!
//! ── THE CONTRACT (test against THIS, not the code) ────────────────────
//!   greet(name: &MyBox<String>) -> String
//!     Returns the greeting `"Hello, {name}!"` where `{name}` is the inner
//!     String of the `MyBox`. The fact that `greet` accepts a
//!     `&MyBox<String>` at all proves DEREF COERCION works: the compiler
//!     chains `&MyBox<String>` -> `&String` -> `&str` for the `&str` param.
//!       - greet(MyBox::new("Ferris")) == "Hello, Ferris!"
//!       - the greeting starts with "Hello, ", ends with "!", and embeds
//!         the exact name in between — no truncation, no extra/missing
//!         punctuation.
//!     Distinct names produce distinct greetings; an empty name still
//!     produces "Hello, !".
//!
//! ── YOUR JOB ──────────────────────────────────────────────────────────
//! Fill `check` with assertions covering at least:
//!   • a normal name → exact greeting "Hello, Ferris!"
//!   • the EXACT punctuation/format — leading "Hello, " AND trailing "!"
//!     (this is the behaviour the bug most likely breaks)
//!   • a different name produces a different, correct greeting
//!   • an empty name → "Hello, !"
//! Always go through the `greet` parameter — never the hidden module — so
//! the same tests run against both impls. Build inputs with `MyBox::new`.

use rust_playground::twin;
use std::ops::Deref;

/// The book's stripped-down Box. Exposed so your tests can build inputs.
pub struct MyBox<T>(T);
impl<T> MyBox<T> {
    pub fn new(x: T) -> MyBox<T> {
        MyBox(x)
    }
}
impl<T> Deref for MyBox<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}

/// Signature of the function under test.
type Greet = fn(&MyBox<String>) -> String;

/// YOUR TEST SUITE. Assert on `greet`'s behaviour per the contract above.
fn check(greet: Greet) {
    todo!(
        "write assertions using `greet`, e.g.\n\
         let name = MyBox::new(String::from(\"Ferris\"));\n\
         assert_eq!(greet(&name), \"Hello, Ferris!\");\n\
         // ...now pin down the exact \"Hello, \" prefix and \"!\" suffix,\n\
         // a second distinct name, and the empty-name case"
    );
}

fn main() {
    twin::verify("ch15_task02", check, impls::good as Greet, impls::bug as Greet);
}

// ──────────────────────────────────────────────────────────────────────
// DON'T READ THIS. Write your tests from the CONTRACT above; let the
// harness tell you whether they catch the bug.
#[doc(hidden)]
mod impls {
    use super::MyBox;
    pub fn good(name: &MyBox<String>) -> String {
        // deref coercion: &MyBox<String> -> &String -> &str
        format!("Hello, {}!", name as &str)
    }
    pub fn bug(name: &MyBox<String>) -> String {
        // planted bug: drops the trailing "!"
        format!("Hello, {}", name as &str)
    }
}
