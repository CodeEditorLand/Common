//! # Route::Project::Dimension_TypeScript: Renders one Wind route-dimension TypeScript value union from the canonical

/// Renders one Wind route-dimension TypeScript value union from the canonical
/// closed enum family (`Shell`, `Workbench`, `ExtensionHost`, `Transport`).
/// The Maintain `CodegenRoute` generator writes the result to Wind's
/// `Source/Configuration/Route/Dimension/<Name>Value.ts`.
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

	let mut Out = String::new();

	let _ = writeln!(Out, "/** {Label} */\n");

	let _ = writeln!(Out, "type Type =");

	for (Index, Value) in Values.iter().enumerate() {
		let _ = writeln!(
			Out,
			"\t| \"{}\"{}",
			Value,
			match Index + 1 == Values.len() {
				true => ";",
				false => "",
			}
		);
	}

	let _ = write!(Out, "\nexport type {{ Type as default }};\n");

	Some(Out)
}

use std::fmt::Write as _;
