//! # Transport::Selector::Test::DefaultSelectionPrefersIPCOnNative: without a required feature, the native priority order prefers IPC

/// Without a required feature, the native priority order still prefers IPC.
#[test]
fn Fn() {
	assert_eq!(
		SelectionSelectorRow::New()
			.SelectBest(&Native::Fn(
				Requirement::EnvironmentRequirement::default()
			))
			.expect("a candidate should be eligible"),
		"IPC"
	);
}

use super::{super::SelectionSelectorRow, Support::Native};
use crate::Transport::Environment::Requirement;
