//! TASK 06 — Hash maps: insert & look up
//! Book: "Storing Keys with Associated Values in Hash Maps"
//! Run:  cargo run --example ch08_task06_hashmap_basics
//!
//! A `HashMap<K, V>` maps keys to values. Not in the prelude — import it:
//!
//!     use std::collections::HashMap;
//!
//!     let mut scores = HashMap::new();
//!     scores.insert(String::from("blue"), 10);   // types inferred here
//!     let v = scores.get("blue");                 // -> Option<&i32>
//!
//! `get` returns `Option<&V>` — `Some(&value)` or `None` if the key is
//! absent. To get an owned `i32` out of `Option<&i32>`, use `.copied()`.
//!
//! ----------------------------------------------------------------------
//! YOUR JOB:
//!   1. `build_scores() -> HashMap<String, i32>`
//!         insert "blue" -> 10 and "red" -> 50, return the map.
//!   2. `get_score(map: &HashMap<String, i32>, team: &str) -> Option<i32>`
//!         look up `team`; return an OWNED i32. HINT: map.get(team).copied()

use std::collections::HashMap;

fn build_scores() -> HashMap<String, i32> {
    todo!("HashMap::new(), insert two entries, return it")
}

fn get_score(map: &HashMap<String, i32>, team: &str) -> Option<i32> {
    todo!("map.get(team).copied()")
}

fn main() {
    let scores = build_scores();
    assert_eq!(get_score(&scores, "blue"), Some(10));
    assert_eq!(get_score(&scores, "red"), Some(50));
    assert_eq!(get_score(&scores, "green"), None, "missing key = None");
    println!("✓ ALL CHECKS PASSED — task06 done. Next: cargo run --example ch08_task07_hashmap_entry");
}
