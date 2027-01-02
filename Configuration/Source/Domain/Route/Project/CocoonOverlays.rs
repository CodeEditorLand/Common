//! # Route::Project::CocoonOverlays: Renders Cocoon's `Overlays.ts` projection: every `.env.Land.*` overlay and

/// Renders Cocoon's `Overlays.ts` projection: every `.env.Land.*` overlay and
/// its optional implied route preset.
pub fn Fn() -> String {
	let Source = "Common::Domain::Route::Overlays";

	let mut Out = String::new();

	Out.push_str(&Header::Fn(
		"Cocoon/Source/Configuration/Route/Value/Overlays.ts",
		"`.env.Land.*` overlays to implied route presets.",
		Source,
		"Configuration/Route/Value/Overlays",
	));

	Out.push_str(crate::Generated::TS_Container_Import);

	Out.push_str("/** Typed body of one overlay preset row: the flat wire key `Name` stays verbatim. */\n");

	Out.push_str("export interface RouteRowBody {\n\treadonly Name: string;\n\n\treadonly Preset?: string;\n}\n\n");

	Out.push_str(Kind_Block::Fn());

	Out.push_str(&Origin_Line::Fn(Source));

	Out.push_str("/** Canonical overlay preset rows: `RouteOverlay:<Name>` with an optional implied preset. */\n");

	Out.push_str("export const OverlayRows: readonly RouteRow[] = [\n");

	for Row in super::super::Overlays::Const {
		let Preset = match Row.Preset {
			Some(Preset) => format!(", Preset: \"{}\"", Quote::Fn(Preset)),

			None => String::new(),
		};

		let Body = format!("Name: \"{}\"{}", Quote::Fn(Row.Name), Preset);

		let _ = write!(
			Out,
			"\tCreateRouteRow(\"RouteOverlay:{}\", {{ {} }}, {{ Origin: RouteOrigin }}),\n",
			Quote::Fn(Row.Name),
			Body
		);
	}

	Out.push_str("];\n\n");

	Out.push_str("/** Flat wire keys (overlay names) mapped verbatim to canonical rows. */\n");

	Out.push_str("export const Overlays: Readonly<Record<string, RouteRow>> = Object.fromEntries(\n\tOverlayRows.map((Row): [string, RouteRow] => [Row.Body.Name, Row]),\n);\n\nexport default Overlays;\n");

	Out
}

use std::fmt::Write as _;

use super::Support::Text::{Quote, Header, Origin_Line, Kind_Block};
