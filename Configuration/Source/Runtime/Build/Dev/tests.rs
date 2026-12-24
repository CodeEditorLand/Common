//! # Build::Dev::tests: tests

use super::Provider::Resolve::Fn as Resolve;

use super::Tracking::Track::Fn as Track;

use std::collections::HashMap;


	fn Env(Pairs:&[(&str, &str)]) -> HashMap<String, String> {
		Pairs
			.iter()
			.map(|(Key, Value)| (Key.to_string(), Value.to_string()))
			.collect()
	}

	#[test]
	fn development_and_debug_are_true() {
		assert!(Resolve(&Env(&[("NODE_ENV", "development")])));

		assert!(Resolve(&Env(&[
			("NODE_ENV", "production"),
			("TAURI_ENV_DEBUG", "true")
		])));
	}

	#[test]
	fn production_without_debug_is_false() {
		assert!(!Resolve(&Env(&[("NODE_ENV", "production")])));
	}

	#[test]
	fn a_provided_value_wins_verbatim() {
		assert!(Resolve(&Env(&[("__DEV__", "true")])));

		assert!(!Resolve(&Env(&[
			("NODE_ENV", "development"),
			("__DEV__", "false")
		])));
	}

	#[test]
	fn tracking_prefers_its_own_value_and_falls_back_to_dev() {
		assert!(!Track(&Env(&[
			("NODE_ENV", "development"),
			("__TRACK_DISPOSABLES__", "false")
		])));

		assert!(Track(&Env(&[("NODE_ENV", "development")])));
	}
