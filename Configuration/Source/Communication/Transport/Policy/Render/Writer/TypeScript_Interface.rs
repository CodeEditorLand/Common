//! # Transport::Policy::Render::Writer::TypeScript_Interface: build one readonly TypeScript interface section

/// Build one readonly TypeScript interface section with typed member rows.
pub fn Fn(Name: &str, Members: &[(&str, &str)]) -> ModuleSection {
	let Rows: Vec<String> = Members
		.iter()
		.map(|(Field, Kind)| ["readonly ", *Field, ": ", *Kind, ";"].join(""))
		.collect();

	Section::Declaration(Patch_New(Patch_Body {
		Name: Name.to_string(),
		Value: Value::Null,
		Kind: Declare_Kind::Interface,
		Export: true,
		Doc: None,
		Type: None,
		Members: Rows,
	}))
}

use Syntactic::TypeScript::{
	Emit::Section,
	Model::{
		Declare::{
			Kind::DeclareKindEnum as Declare_Kind,
			Patch::{Body as Patch_Body, New as Patch_New},
		},
		Module::Section::ModuleSection,
		Value::ModelValueEnum as Value,
	},
};
