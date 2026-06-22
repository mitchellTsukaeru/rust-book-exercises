//! Buggy-twin harness for the "write your own tests" tasks (chapters after
//! ch11 Testing).
//!
//! Up to ch11 the author wrote the tests and you filled the implementation.
//! From ch12 on it flips: the implementation is written (and hidden) and YOU
//! write the tests. To prove a test suite is worth anything, [`verify`] runs
//! your `check` closure against two implementations with the SAME signature:
//!
//!   * `good` — the correct one. Your tests MUST pass against it.
//!   * `bug`  — the same function with one planted defect. Your tests MUST
//!              fail against it (i.e. actually catch the bug).
//!
//! A suite that passes on both tests nothing, so the harness rejects it. An
//! empty / `todo!()` `check` panics on the first run and is rejected too.

use std::panic::{self, AssertUnwindSafe};

/// Run the learner's `check` against the correct and buggy implementations.
///
/// `check` receives the function-under-test (type `F`, e.g. a `fn` pointer)
/// and asserts on its behaviour. Pass both impls coerced to the same `F`,
/// e.g. `verify("ch12_task01", check, impls::good as Sig, impls::bug as Sig)`.
pub fn verify<F, C>(name: &str, check: C, good: F, bug: F)
where
    F: Copy,
    C: Fn(F),
{
    // 1) Tests must PASS on the correct impl. A todo!()/wrong assertion
    //    panics here and stops the run — fix your tests first.
    check(good);

    // 2) Tests must FAIL on the buggy impl. Mute the panic hook so the
    //    planted bug's backtrace isn't mistaken for a real error.
    let prev = panic::take_hook();
    panic::set_hook(Box::new(|_| {}));
    let caught = panic::catch_unwind(AssertUnwindSafe(|| check(bug))).is_err();
    panic::set_hook(prev);

    assert!(
        caught,
        "✗ {name}: your tests PASS on the buggy implementation — so they \
         don't pin down the behaviour the contract describes. Add or tighten \
         a case until it catches the bug, then re-run."
    );

    println!("✓ {name}: tests pass on the correct impl AND catch the planted bug.");
}
