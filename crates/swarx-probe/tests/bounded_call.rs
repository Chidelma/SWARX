use std::thread;
use std::time::{Duration, Instant};

use swarx_probe::BoundedCall;

#[test]
fn returns_a_quick_answer() {
    assert_eq!(BoundedCall::run("quick", || Some(7)), Some(7));
}

#[test]
fn gives_up_on_a_call_that_hangs() {
    let started = Instant::now();
    let answer = BoundedCall::run("slow", || {
        thread::sleep(Duration::from_secs(3));
        Some(1)
    });
    assert_eq!(answer, None);
    assert!(started.elapsed() < Duration::from_secs(2));
}

#[test]
fn does_not_start_a_second_call_while_one_hangs() {
    let _ = BoundedCall::run("stuck", || {
        thread::sleep(Duration::from_secs(3));
        Some(1)
    });
    let started = Instant::now();
    assert_eq!(BoundedCall::run("stuck", || Some(2)), None);
    assert!(started.elapsed() < BoundedCall::WAIT);
}
