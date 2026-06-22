//! TASK 07 — The entry API: insert-if-absent
//! Book: "Adding a Key and Value Only If a Key Isn't Present" +
//!       "Updating a Value Based on the Old Value"
//! Run:  cargo run --example ch08_task07_hashmap_entry
//!
//! `entry(key)` gives you a handle to a slot (present or not).
//! `.or_insert(default)` inserts `default` if absent, then returns a
//! `&mut V` to the value either way — so you can update it in place:
//!
//!     let count = map.entry(key).or_insert(0);  // &mut i32
//!     *count += 1;                              // bump via deref
//!
//! This is the idiomatic counter — no "does it exist yet?" branching.
//!
//! ----------------------------------------------------------------------
//! YOUR JOB:
//!   `count_chars(s: &str) -> HashMap<char, u32>`
//!     count how many times each character appears.
//!     For each `c` in s.chars(): bump map.entry(c).or_insert(0).

use std::collections::HashMap;

fn count_chars(s: &str) -> HashMap<char, u32> {
    todo!("for c in s.chars(): *map.entry(c).or_insert(0) += 1")
}

fn main() {
    let counts = count_chars("aabbbc");
    assert_eq!(counts.get(&'a'), Some(&2));
    assert_eq!(counts.get(&'b'), Some(&3));
    assert_eq!(counts.get(&'c'), Some(&1));
    assert_eq!(counts.get(&'z'), None, "unseen char absent");
    assert!(count_chars("").is_empty(), "empty input = empty map");
    println!("✓ ALL CHECKS PASSED — task07 done. Next: cargo run --example ch08_task08_word_count");
}
