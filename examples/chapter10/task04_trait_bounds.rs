//! TASK 04 — Traits as parameters (trait bounds)
//! Book: "Traits as Parameters"
//! Run:  cargo run --example ch10_task04_trait_bounds
//!
//! A function can accept ANY type that implements a trait using `impl
//! Trait` in the parameter position:
//!
//!     fn notify(item: &impl Summary) {
//!         println!("Breaking! {}", item.summarize());
//!     }
//!
//! This is sugar for the generic trait-bound form:
//!
//!     fn notify<T: Summary>(item: &T) { ... }
//!
//! Either way, inside the function you may only call methods the bound
//! guarantees — here, `summarize`.
//!
//! ----------------------------------------------------------------------
//! YOUR JOB:
//!   `describe(item: &impl Summary) -> String`
//!     return the item's summary prefixed with "News: ".
//!     Example: an item summarizing to "storm" gives "News: storm".
//!     HINT: format!("News: {}", item.summarize())

trait Summary {
    fn summarize(&self) -> String;
}

struct Weather {
    report: String,
}

impl Summary for Weather {
    fn summarize(&self) -> String {
        self.report.clone()
    }
}

fn describe(item: &impl Summary) -> String {
    todo!("prefix the item summary with the text News and a colon")
}

fn main() {
    let w = Weather { report: String::from("storm") };
    assert_eq!(describe(&w), "News: storm");

    let sunny = Weather { report: String::from("clear skies") };
    assert_eq!(describe(&sunny), "News: clear skies");
    println!("✓ ALL CHECKS PASSED — task04 done. Next: cargo run --example ch10_task05_lifetimes_fn");
}
