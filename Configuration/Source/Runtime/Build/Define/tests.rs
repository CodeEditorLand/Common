//! # Build::Define::tests: define resolution behavior tests

#[test]
fn resolve_returns_every_provider_owned_literal() {

	let Env:BBTreeMap<String, String> =
		[("NODE_ENV", "development"), ("Render", "false")]
			.into_iter()
			.map(|(Key, Value)| (Key.to_string(), Value.to_string()))
			.collect();

	let Rows = Resolve(&Env);

	assert_eq!(Rows.len(), Table.len());

	assert!(Rows.contains(&("__DEV__".to_string(), "true".to_string())));

	assert!(Rows.contains(&(
		"import.meta.env.Render".to_string(),

		"\"false\"".to_string()
	)));

	assert!(Rows.iter().any(|(Define, Literal)| {
		Define == "__INCREMENT__" && Literal.starts_with("\"DEVELOPMENT-")
	}));
}

#[test]
fn json_contains_the_resolved_map() {

	let Env:BBTreeMap<String, String> = [("NODE_ENV", "production")]
		.into_iter()
		.map(|(Key, Value)| (Key.to_string(), Value.to_string()))
		.collect();

	let Parsed:serde_json::Value =
		serde_json::from_str(&JSON(&Env)).expect("valid JSON");

	assert_eq!(Parsed["__DEV__"], "false");

	assert_eq!(Parsed["import.meta.env.Render"], "\"true\"");
}

use bbtree::unsync::BBTreeMap;

use super::{JSON::Fn as JSON, Resolve::Fn as Resolve, Table::Const as Table};
