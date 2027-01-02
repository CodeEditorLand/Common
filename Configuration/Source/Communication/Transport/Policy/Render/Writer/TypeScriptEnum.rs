//! # Transport::Policy::Render::Writer::TypeScriptEnum: build one generated TypeScript enum object and type alias

/// Build the enum object section and its paired type-alias section.
pub fn Fn(Name: &str, Variants: &[(&str, &str)]) -> [ModuleSection; 2] {
	let Members: Vec<(String, Value)> = Variants
		.iter()
		.map(|(Variant, Text)| ((*Variant).to_string(), Value::String((*Text).to_string())))
		.collect();

	let Value_Section = Section::Const(
		Name,
		true,
		None,
		None,
		Value::AsConst(Box::new(Value::Object_Spaced(Members))),
	);

	let Alias = Type::Named(["(typeof ", Name, ")[keyof typeof ", Name, "]"].join(""));

	let Type_Section = Section::Type_Alias(Name, true, Alias);

	[Value_Section, Type_Section]
}

use Syntactic::TypeScript::{
	Emit::Section,
	Model::{
		Module::Section::ModuleSection,
		Type::TypeScriptModelEnum as Type,
		Value::ModelValueEnum as Value,
	},
};
