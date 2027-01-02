//! # Route::Project::MountainPresets: Renders Cocoon's `MountainPresets.ts` projection: the 23 canonical preset

/// Renders Cocoon's `MountainPresets.ts` projection: the 23 canonical preset
/// rows with their dimensions and compile atoms.
pub fn Fn() -> String {
	let Source = "Common::Domain::Route::Presets";

	let mut Rows: Vec<&super::super::Presets::Row::Struct> = super::super::Presets::Const::Const
		.iter()
		.filter(|Each| matches!(Each.Kind, super::super::Presets::Kind::Enum::Preset))
		.collect();

	Rows.sort_by(|Left, Right| Left.Name.cmp(Right.Name));

	let mut Out = String::new();

	Out.push_str(&Header::Fn(
		"Cocoon/Source/Configuration/Route/Value/MountainPresets.ts",
		"the 23 canonical Mountain route preset rows.",
		Source,
		"Configuration/Route/Value/MountainPresets",
	));

	Out.push_str(crate::Generated::TS_Container_Import);

	Out.push_str("/** Typed body of one Mountain preset row: the flat wire key `Name` stays verbatim. */\n");

	Out.push_str("export interface RouteRowBody {\n\treadonly Compile: readonly string[];\n\n\treadonly ExtensionHost: string;\n\n\treadonly Name: string;\n\n\treadonly Shell: string;\n\n\treadonly Transport: string;\n\n\treadonly Workbench: string;\n}\n\n");

	Out.push_str(Kind_Block::Fn());

	Out.push_str(&Origin_Line::Fn(Source));

	Out.push_str("/** Canonical Mountain preset rows: `MountainPreset:<Name>` with the preset dimensions. */\n");

	Out.push_str("export const MountainPresetRows: readonly RouteRow[] = [\n");

	for Row in Rows {
		let Body = format!(
			"Compile: {}, ExtensionHost: \"{}\", Name: \"{}\", Shell: \"{}\", Transport: \"{}\", Workbench: \"{}\"",
			Compile_Array::Fn(Row.Compile),
			Quote::Fn(Row.ExtensionHost),
			Quote::Fn(Row.Name),
			Quote::Fn(Row.Shell),
			Quote::Fn(Row.Transport),
			Quote::Fn(Row.Workbench)
		);

		let _ = write!(
			Out,
			"\tCreateRouteRow(\"MountainPreset:{}\", {{ {} }}, {{ Origin: RouteOrigin }}),\n",
			Quote::Fn(Row.Name),
			Body
		);
	}

	Out.push_str("];\n\n");

	Out.push_str("/** Flat wire keys (preset names) mapped verbatim to canonical rows. */\n");

	Out.push_str("export const MountainPresets: Readonly<Record<string, RouteRow>> = Object.fromEntries(\n\tMountainPresetRows.map((Row): [string, RouteRow] => [Row.Body.Name, Row]),\n);\n\nexport default MountainPresets;\n");

	Out
}

use std::fmt::Write as _;

use super::Support::Text::{Quote, Header, Origin_Line, Kind_Block, Compile_Array};
