//! # Transport::CircuitBreaker::Configuration::Test::HalfOpenClosesAfterSuccessThreshold: the breaker opens, probes half-open and closes after SuccessThreshold

/// The breaker opens at `FailureThreshold`, allows a probe after
/// `ResetTimeout` (half-open) and closes only after `SuccessThreshold`
/// successful probes; a failure in half-open reopens it.
#[test]
fn Fn() {
	let mut Breaker = Breaker::New(Struct {
		FailureThreshold:2,

		ResetTimeout:Duration::from_millis(10),

		SuccessThreshold:2,
	});

	Breaker.RecordFailure();

	assert!(Breaker.IsClosed());

	Breaker.RecordFailure();

	assert!(!Breaker.IsClosed());

	std::thread::sleep(Duration::from_millis(15));

	assert!(Breaker.IsClosed(), "half-open probe allowed");

	Breaker.RecordSuccess();

	assert!(Breaker.IsClosed());

	assert_eq!(Breaker.FailureCount, 2, "one probe is not enough");

	Breaker.RecordSuccess();

	assert!(Breaker.IsClosed());

	assert_eq!(Breaker.FailureCount, 0, "closed after two probes");
}

use std::time::Duration;

use super::super::Struct;
use super::super::super::Struct as Breaker;
