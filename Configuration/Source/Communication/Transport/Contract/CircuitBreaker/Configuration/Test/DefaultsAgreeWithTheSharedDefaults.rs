//! # Transport::CircuitBreaker::Configuration::Test::DefaultsAgreeWithTheSharedDefaults: projected defaults equal Struct::default

/// The projected defaults equal `Struct::default` for threshold and
/// reset timeout.
#[test]
fn Fn() {

	let View = Struct::from(&Config::Struct::default());

	let Fallback = Struct::default();

	assert_eq!(View.FailureThreshold, Fallback.FailureThreshold);

	assert_eq!(View.ResetTimeout, Fallback.ResetTimeout);
}

use super::super::Struct;

use crate::Transport::Config;
