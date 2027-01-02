//! # InitData::Project: render the generated Cocoon InitData defaults TypeScript projection
//!
//! ## Contract
//!
//! - `TypeScript() -> String`: renders Cocoon's
//!   `Element/Cocoon/Source/Protocol/Tiles/Value/InitDataDefaults.ts` through
//!   `Syntactic::TypeScript::Emit` from `Defaults::Rows`: one authored module
//!   header, one typed `const InitDataDefaults` object array with a typed
//!   `ReadonlyArray<{ readonly Field: string; readonly Value: unknown; readonly
//!   Reason: string; }>` annotation and one typed default export.
//! - `MUST` derive every field path, value, reason and row order from
//!   `Defaults::Rows`; no second hand table and no hand-escaped string literal
//!   (OXC owns string quoting and type/value printing).
//! - `MUST` emit deterministic bytes; the Maintain `Codegen InitData` verb
//!   writes them to the Cocoon path (`cargo run -q -p Maintain -- Codegen
//!   InitData`); checked-in bytes are refreshed by that regen, never hand-edited.
//!
//! ## Limits
//!
//! - Does not write files; the Maintain Codegen InitData generator owns the
//!   write path, stage cache, freshness and provenance.
//! - Does not type-check TypeScript; Cocoon's tsc does.

/// Authored JSDoc module header above the typed constant.
const Header: &str = "/**\n * # Cocoon/Source/Protocol/Tiles/Value/InitDataDefaults.ts: explicit InitData defaults.\n *\n * @module Protocol/Tiles/Value/InitDataDefaults\n */\n\n";

/// Authored doc comment of the defaults constant.
const Doc: &str = "/**\n * Explicit `InitData` defaults with the reason each default is chosen.\n *\n * `environment.appLanguage` and `environment.appUriScheme` are not listed\n * here: they are resolved from the host (`Protocol/InitData`'s\n * `ResolveLanguage` / `ResolveURIScheme`), so their values are\n * environment-dependent rather than fixed defaults.\n */";

/// Maps one typed default value to the shared TypeScript value model.
fn Literal(Default: super::Defaults::Value) -> Value {
	match Default {
		super::Defaults::Value::Bool(Inner) => Value::Bool(Inner),

		super::Defaults::Value::Integer(Inner) => Value::Number(Inner as f64),

		super::Defaults::Value::Null => Value::Null,

		super::Defaults::Value::String(Inner) => Value::String(Inner.to_string()),
	}
}

/// Builds the typed `ReadonlyArray<{ readonly Field: string; readonly Value: unknown; readonly Reason: string; }>` annotation.
fn Annotation() -> Type {
	Type::Generic(
		String::from("ReadonlyArray"),
		vec![Type::Object(vec![
			Type_Property {
				Name: String::from("Field"),
				Type: Type::Named(String::from("string")),
				Readonly: true,
				Optional: false,
			},
			Type_Property {
				Name: String::from("Value"),
				Type: Type::Named(String::from("unknown")),
				Readonly: true,
				Optional: false,
			},
			Type_Property {
				Name: String::from("Reason"),
				Type: Type::Named(String::from("string")),
				Readonly: true,
				Optional: false,
			},
		])],
	)
}

/// Builds one typed default row object (`Field`, `Reason`, `Value` order).
fn Row(Default: &super::Defaults::Row) -> Value {
	Value::Object_Spaced(vec![
		(String::from("Field"), Value::String(Default.Field.to_string())),

		(String::from("Reason"), Value::String(Default.Reason.to_string())),

		(String::from("Value"), Literal(Default.Value)),
	])
}

/// Renders the generated Cocoon `InitDataDefaults.ts` projection bytes.
pub fn TypeScript() -> String {
	let Defaults =
		Value::Array(super::Defaults::Rows.iter().map(|Each| Row(Each)).collect());

	let Constant = Section::Const_Typed(
		"InitDataDefaults",
		false,
		Some(Doc),
		Some(Annotation()),
		Defaults,
	)
	.expect("initdata-defaults const renders");

	let Sections = vec![
		Section::Text(Header),
		Constant,
		Section::Default_Export(
			None,
			Value::Reference(String::from("InitDataDefaults")),
		),
	];

	Module::Fn(Sections).expect("initdata-defaults TypeScript module renders")
}

#[cfg(test)]
mod Tests {
	use super::TypeScript;
	use crate::Domain::InitData::Defaults::{Rows, Value};

	#[test]
	fn projection_renders_every_owner_default_in_order() {
		let Text = TypeScript();

		assert_eq!(Text, TypeScript());

		assert!(Text.contains("const InitDataDefaults:"), "{Text}");

		assert!(Text.contains("export default InitDataDefaults;"), "{Text}");

		assert_eq!(Rows.len(), 12);

		let mut Cursor = 0usize;

		for Row in Rows {
			let Field = Text[Cursor..].find(Row.Field).unwrap_or_else(|| {
				panic!("field {} renders in order: {Text}", Row.Field)
			});

			Cursor += Field + Row.Field.len();

			let Reason =
				Text[Cursor..].find(Row.Reason).unwrap_or_else(|| {
					panic!("reason for {} renders in order: {Text}", Row.Field)
				});

			Cursor += Reason + Row.Reason.len();

			let Expected = match Row.Value {
				Value::Bool(Inner) => Inner.to_string(),

				Value::Integer(Inner) => Inner.to_string(),

				Value::Null => String::from("null"),

				Value::String(Inner) => Inner.to_string(),
			};

			let At = Text[Cursor..].find(Expected.as_str()).unwrap_or_else(|| {
				panic!("value for {} renders as {Expected}: {Text}", Row.Field)
			});

			Cursor += At + Expected.len();
		}
	}
}

use Syntactic::TypeScript::{
	Emit::{Module, Section},
	Model::{
		Type::{Type_Property, TypeScriptModelEnum as Type},
		Value::ModelValueEnum as Value,
	},
};
