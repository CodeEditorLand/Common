//! # Transport::Selector::Test::DefaultSelectionPrefersIPCOnNative: without a required feature, the native priority order prefers IPC

use super::super::Struct;
use super::Support::Native;
use crate::Transport::Environment::Requirement;

/// Without a required feature, the native priority order still prefers IPC.
#[test]
fn Fn() {
	assert_eq!(
		Struct::New()
			.SelectBest(&Native::Fn(Requirement::Struct::default()))
			.expect("a candidate should be eligible"),
		"IPC"
	);
}
