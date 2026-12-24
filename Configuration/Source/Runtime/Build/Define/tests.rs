//! # Build::Define::tests: tests

use super::Table::Const as Table;

use super::Resolve::Fn as Resolve;

use super::Json::Fn as Json;

	use std::{collections::HashMap, path::PathBuf};


	/// Guards against drift between `Table` and its TS mirror at
	/// `Element/Wind/Source/Configuration/Defines.ts`. A standalone Common
	/// checkout has no Wind sibling: that is `NotEvaluated`, never agreement.
	#[test]
	fn DefineMirrorAgrees() {
		let At = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
			.join("../Wind/Source/Configuration/Defines.ts");

		let Text = C!(Take_Ok(std::fs::read_to_string(&At), Each, _, {
			println!("NotEvaluated: {} missing", At.display());

			return;
		}));

		for (Define, Env, Default, Kind) in Table {
			assert!(
				Text.contains(&format!(
					"\t{{\n\t\tDefine: \"{Define}\",\n\t\tEnv: \"{Env}\",\n\t\tDefault: \"{Default}\",\n\t\tKind: \"{Kind}\"\n\t}}"
				)),

				"define {Define} ({Kind}) missing from Defines.ts"
			);
		}

		assert_eq!(
			Text.lines()
				.filter(|Line| Line.starts_with("\t\tDefine: "))
				.count(),
			Table.len()
		);
	}

	#[test]
	fn resolve_returns_every_provider_owned_literal() {
		let Env:HashMap<String, String> =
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
		let Env:HashMap<String, String> = [("NODE_ENV", "production")]
			.into_iter()
			.map(|(Key, Value)| (Key.to_string(), Value.to_string()))
			.collect();

		let Parsed:serde_json::Value =
			serde_json::from_str(&Json(&Env)).expect("valid JSON");

		assert_eq!(Parsed["__DEV__"], "false");

		assert_eq!(Parsed["import.meta.env.Render"], "\"true\"");
	}
