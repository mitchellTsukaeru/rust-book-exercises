//! TASK 08 — Capstone: word frequency + find the max
//! Book: pulls together Vec / String / HashMap
//! Run:  cargo run --example ch08_task08_word_count
//!
//! The classic: count words in text, then find the most common. Combines
//! everything from this chapter — split a string, tally into a HashMap,
//! iterate the map to pick a winner.
//!
//! Useful pieces:
//!     text.split_whitespace()           // iterator of &str words
//!     map.entry(word.to_string())...    // own the key (HashMap owns keys)
//!     map.iter()                        // (&K, &V) pairs
//!     iter.max_by_key(|(_, &count)| count)   // pick the biggest
//!
//! ----------------------------------------------------------------------
//! YOUR JOB:
//!   1. `word_count(text: &str) -> HashMap<String, u32>`
//!         tally each whitespace-separated word (entry + or_insert).
//!   2. `most_common(text: &str) -> Option<String>`
//!         the word with the highest count; None if text has no words.
//!         HINT: build the map, then `.into_iter().max_by_key(|(_, c)| *c)`
//!               and `.map(|(word, _)| word)`.

use std::collections::HashMap;

fn word_count(text: &str) -> HashMap<String, u32> {
    todo!("split_whitespace(), tally each word with entry().or_insert(0)")
}

fn most_common(text: &str) -> Option<String> {
    todo!("build the count map, pick the key with the max count")
}

fn main() {
    let counts = word_count("the cat the dog the");
    assert_eq!(counts.get("the"), Some(&3));
    assert_eq!(counts.get("cat"), Some(&1));
    assert_eq!(counts.get("dog"), Some(&1));

    assert_eq!(most_common("the cat the dog the"), Some(String::from("the")));
    assert_eq!(most_common("solo"), Some(String::from("solo")));
    assert_eq!(most_common("   "), None, "no words = None");
    assert_eq!(most_common(""), None, "empty = None");

    println!("✓ ALL CHECKS PASSED — task08 done. Chapter 08 complete! 🦀");
}
