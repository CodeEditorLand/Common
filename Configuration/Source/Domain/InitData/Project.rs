//! # InitData::Project: render the generated Cocoon InitData defaults TypeScript projection
//!
//! ## Contract
//!
//! - `TypeScript() -> String`: renders Cocoon's
//!   `Element/Cocoon/Source/Protocol/Tiles/Value/InitDataDefaults.ts` (the 12
//!   `Field`/`Value`/`Reason` rows and the default export) from
//!   `Defaults::Rows`.
//! - `MUST` derive every field path, value, reason and row order from
//!   `Defaults::Rows`; no second hand table.
//! - `MUST` emit deterministic bytes byte-identical to the checked-in
//!   projection (LF line endings, pure `String` push order).
//!
//! ## Limits
//!
//! - Does not write files; the Maintain Codegen InitData generator (task-250/
//!   task-298 owner) writes the returned text and owns freshness.
//! - Does not type-check TypeScript; Cocoon's `tsc` does.

/// Escapes one TypeScript double-quoted string literal body.
fn Quote(Text: &str) -> String {
	let mut Out = String::new();

	for Character in Text.chars() {
		match Character {
			'\\' => Out.push_str("\\\\"),

			'"' => Out.push_str("\\\""),

			'\n' => Out.push_str("\\n"),

			'\r' => Out.push_str("\\r"),

			'\t' => Out.push_str("\\t"),

			Each => Out.push(Each),
		}
	}

	Out
}

/// Renders one typed default value as its TypeScript literal.
fn Literal(Value: super::Defaults::Value) -> String {
	match Value {
		super::Defaults::Value::Bool(Inner) => Inner.to_string(),

		super::Defaults::Value::Integer(Inner) => Inner.to_string(),

		super::Defaults::Value::Null => String::from("null"),

		super::Defaults::Value::String(Inner) => format!("\"{}\"", Quote(Inner)),
	}
}

/// Renders the generated Cocoon `InitDataDefaults.ts` projection bytes.
pub fn TypeScript() -> String {
	let mut Out = String::new();

	Out.push_str("/**\n");

	Out.push_str(" * # Cocoon/Source/Protocol/Tiles/Value/InitDataDefaults.ts: explicit InitData defaults.\n");

	Out.push_str(" *\n");

	Out.push_str(" * @module Protocol/Tiles/Value/InitDataDefaults\n");

	Out.push_str(" */\n\n");

	Out.push_str("/**\n");

	Out.push_str(" * Explicit `InitData` defaults with the reason each default is chosen.\n");

	Out.push_str(" *\n");

	Out.push_str(" * `environment.appLanguage` and `environment.appUriScheme` are not listed\n");

	Out.push_str(" * here: they are resolved from the host (`Protocol/InitData`'s\n");

	Out.push_str(" * `ResolveLanguage` / `ResolveURIScheme`), so their values are\n");

	Out.push_str(" * environment-dependent rather than fixed defaults.\n");

	Out.push_str(" */\n");

	Out.push_str("const InitDataDefaults: ReadonlyArray<{\n");

	Out.push_str("\treadonly Field: string;\n\n");

	Out.push_str("\treadonly Value: unknown;\n\n");

	Out.push_str("\treadonly Reason: string;\n");

	Out.push_str("}> = [\n");

	let Total = super::Defaults::Rows.len();

	for (Index, Row) in super::Defaults::Rows.iter().enumerate() {
		Out.push_str("\t{\n");

		Out.push_str(&format!("\t\tField: \"{}\",\n\n", Quote(Row.Field)));

		Out.push_str(&format!("\t\tReason: \"{}\",\n\n", Quote(Row.Reason)));

		Out.push_str(&format!("\t\tValue: {},\n", Literal(Row.Value)));

		Out.push_str("\t},\n");

		if Index + 1 < Total {
			Out.push('\n');
		}
	}

	Out.push_str("];\n\n");

	Out.push_str("export default InitDataDefaults;\n");

	Out
}
