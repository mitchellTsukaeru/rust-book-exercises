//! TASK 03 — Defining traits + default methods
//! Book: "Traits: Defining Shared Behavior"
//! Run:  cargo run --example ch10_task03_trait_define
//!
//! A trait names a set of behavior types can share:
//!
//!     trait Summary {
//!         fn summarize(&self) -> String {
//!             String::from("(read more...)")   // DEFAULT implementation
//!         }
//!     }
//!
//! A type opts in with `impl Trait for Type`. It may override the default
//! or, by writing an empty impl block, just inherit it:
//!
//!     impl Summary for Tweet {
//!         fn summarize(&self) -> String { format!("@{}", self.user) }
//!     }
//!     impl Summary for Article {}   // uses the default
//!
//! ----------------------------------------------------------------------
//! YOUR JOB:
//!   1. Define `trait Summary` with a default `summarize(&self) -> String`
//!      returning "(read more...)".
//!   2. `impl Summary for Tweet` overriding summarize to return "@user"
//!      (the user field, prefixed with '@'). HINT: format!("@{}", self.user)
//!   3. `impl Summary for Article {}` so it uses the default.

struct Tweet {
    user: String,
}

struct Article {
    #[allow(dead_code)]
    headline: String,
}

trait Summary {
    fn summarize(&self) -> String {
        todo!("return the default \"(read more...)\"")
    }
}

impl Summary for Tweet {
    fn summarize(&self) -> String {
        todo!("override: return the user prefixed with '@', e.g. via format!")
    }
}

impl Summary for Article {}

fn main() {
    let tweet = Tweet { user: String::from("ferris") };
    assert_eq!(tweet.summarize(), "@ferris", "Tweet overrides the default");

    let article = Article { headline: String::from("Rust rocks") };
    assert_eq!(article.summarize(), "(read more...)", "Article uses the default");
    println!("✓ ALL CHECKS PASSED — task03 done. Next: cargo run --example ch10_task04_trait_bounds");
}
