//! # Build::Increment::tests: tests


	fn Env(Pairs:&[(&str, &str)]) -> HashMap<String, String> {
		Pairs
			.iter()
			.map(|(Key, Value)| (Key.to_string(), Value.to_string()))
			.collect()
	}

	#[test]
	fn supplied_digest_gets_the_environment_prefix() {
		assert_eq!(
			Resolve(&Env(&[
				("NODE_ENV", "development"),
				("Increment", "abc123")
			])),
			"DEVELOPMENT-abc123"
		);

		assert_eq!(
			Resolve(&Env(&[
				("NODE_ENV", "production"),
				("Increment", "def456")
			])),
			"PRODUCTION-def456"
		);
	}

	#[test]
	fn development_fallback_is_not_unversioned() {
		let Value = Resolve(&Env(&[("NODE_ENV", "development")]));

		assert!(Value.starts_with("DEVELOPMENT-"));

		assert_ne!(Value, "DEVELOPMENT-Unversioned");
	}

	#[test]
	fn production_fallback_is_unversioned() {
		assert_eq!(
			Resolve(&Env(&[("NODE_ENV", "production")])),
			"PRODUCTION-Unversioned"
		);
	}

	#[test]
	fn an_already_resolved_increment_wins_verbatim() {
		assert_eq!(
			Resolve(&Env(&[
				("NODE_ENV", "development"),
				("Increment", "raw-digest"),
				("__INCREMENT__", "DEVELOPMENT-already-resolved"),
			])),
			"DEVELOPMENT-already-resolved"
		);
	}

use super::Resolve::Fn as Resolve;

use super::Value::Fn as Value;

use std::collections::HashMap;
