use crate::cli::sources::crates_io::reserve_slot;
use std::time::{Duration, Instant};

#[test]
fn first_request_does_not_wait() {
    let now = Instant::now();
    let mut next = now;
    assert_eq!(reserve_slot(&mut next, now), Duration::ZERO);
}

#[test]
fn consecutive_requests_are_spaced_one_second() {
    let now = Instant::now();
    let mut next = now;
    assert_eq!(reserve_slot(&mut next, now), Duration::ZERO);
    assert_eq!(reserve_slot(&mut next, now), Duration::from_secs(1));
    assert_eq!(reserve_slot(&mut next, now), Duration::from_secs(2));
}

#[test]
fn no_wait_after_idle_time() {
    let now = Instant::now();
    let mut next = now;
    reserve_slot(&mut next, now);
    let later = now + Duration::from_secs(5);
    assert_eq!(reserve_slot(&mut next, later), Duration::ZERO);
}
