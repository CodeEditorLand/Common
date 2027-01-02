//! # Route::Project::Dimension_TypeScript: Renders one Wind route-dimension TypeScript value union from the canonical

/// Renders one Wind route-dimension TypeScript value union from the canonical
/// closed enum family (`Shell`, `Workbench`, `ExtensionHost`, `Transport`,
/// `Compile`) through typed `Syntactic::TypeScript::Emit::Module` sections: the
/// authored JSDoc label, the non-exported `Dimension<Name>Value` literal-union
/// type alias and the local `export type { Dimension<Name>Value as default }`
/// re-export. The Maintain `CodegenRoute` generator writes the result to Wind's
/// `Source/Configuration/Route/Dimension/<Name>Value.ts` (the canonical
/// `Dimension<Name>Value` alias matches the checked-in Wind projections).
pub fn Fn(Name: &str) -> Option<String> {
	let (Label, Values): (&str, Vec<&'static str>) = match Name {
		"Shell" => {
			(
				"Shell dimension: who owns the window.",
				super::super::Dimension::Shell::Enum::ALL
					.iter()
					.map(|Each| Each.As_Str())
					.collect(),
			)
		},

		"Workbench" => {
			(
				"Workbench dimension: how the UI is obtained.",
				super::super::Dimension::Workbench::Enum::ALL
					.iter()
					.map(|Each| Each.As_Str())
					.collect(),
			)
		},

		"ExtensionHost" => {
			(
				"Extension-host dimension: where the extension host runs.",
				super::super::Dimension::ExtensionHost::Enum::ALL
					.iter()
					.map(|Each| Each.As_Str())
					.collect(),
			)
		},

		"Transport" => {
			(
				"Renderer transport dimension.",
				super::super::Dimension::Transport::Enum::ALL
					.iter()
					.map(|Each| Each.As_Str())
					.collect(),
			)
		},

		"Compile" => {
			(
				"Compile dimension: which Rest flavour/compile output the route needs.",
				super::super::Dimension::Compile::Enum::ALL
					.iter()
					.map(|Each| Each.As_Str())
					.collect(),
			)
		},

		_ => return None,
	};

	let Alias = format!("Dimension{Name}Value");

	let Doc = format!("/** {Label} */");

	let Members: Vec<Type> = Values
		.iter()
		.map(|Each| Type::Literal((*Each).to_string()))
		.collect();

	let Sections = vec![
		Section::Type_Alias_Typed(
			&Alias,
			false,
			Type::Union(Members),
			Some(&Doc),
			Vec::new(),
		),
		Section::Export_Named(&[(&Alias, Some("default"))], true),
	];

	Module::Fn(Sections).ok()
}

use Syntactic::TypeScript::{
	Emit::{Module, Section},
	Model::Type::TypeScriptModelEnum as Type,
};
