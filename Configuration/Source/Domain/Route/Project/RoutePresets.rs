//! # Route::Project::RoutePresets: Renders Wind's `RoutePresets.ts` projection.

/// Renders Wind's `RoutePresets.ts` projection.
pub fn Fn() -> String {
	let Source = "Common::Domain::Route::Routes";

	let mut Out = String::new();

	Out.push_str(&Header::Fn(
		"Wind/Source/Configuration/Route/Value/RoutePresets.ts",
		"named `LandRoute` presets and their route shape.",
		Source,
		"Configuration/Route/Value/RoutePresets",
	));

	Out.push_str(crate::Generated::TS_Container_Import);

	Out.push_str("import type MappingRow from \"../Contract/MappingRow.js\";\n\n");

	Out.push_str("/** Typed body of one route preset row: the flat wire key `Name` stays verbatim. */\n");

	Out.push_str("export interface RouteRowBody extends MappingRow {\n\treadonly Name: string;\n}\n\n");

	Out.push_str(Kind_Block::Fn());

	Out.push_str(&Origin_Line::Fn(Source));

	Out.push_str("/** Canonical route preset rows: `RoutePreset:<Name>` with the preset shape body. */\n");

	Out.push_str("export const RoutePresetRows: readonly RouteRow[] = [\n");

	for Row in Routes::All_Presets::Fn() {
		let mut Body = String::new();

		if let Some(Literal) = Axes_Literal::Fn(Row.Axes) {
			let _ = write!(Body, "Axes: {{ {} }}, ", Literal);
		}

		let _ = write!(
			Body,
			"Compile: {}, ExtensionHost: \"{}\", Name: \"{}\", Shell: \"{}\", Transport: \"{}\", Workbench: \"{}\"",
			Compile_Array::Fn(Row.Compile.as_slice()),
			Quote::Fn(Row.ExtensionHost),
			Quote::Fn(Row.Name),
			Quote::Fn(Row.Shell),
			Quote::Fn(Row.Transport),
			Quote::Fn(Row.Workbench)
		);

		let _ = write!(
			Out,
			"\tCreateRouteRow(\"RoutePreset:{}\", {{ {} }}, {{ Origin: RouteOrigin }}),\n",
			Quote::Fn(Row.Name),
			Body
		);
	}

	Out.push_str("];\n\n");

	Out.push_str("/** Flat wire keys (preset names) mapped verbatim to canonical rows. */\n");

	Out.push_str("export const RoutePresets: Readonly<Record<string, RouteRow>> = Object.fromEntries(\n\tRoutePresetRows.map((Row): [string, RouteRow] => [Row.Body.Name, Row]),\n);\n\nexport default RoutePresets;\n");

	Out
}

use super::super::Routes;
use std::fmt::Write as _;

use super::Support::Text::{Quote, Axes_Literal, Header, Origin_Line, Kind_Block, Compile_Array};
