//! # Route::Project::Profiles: Renders Wind's `Profiles.ts` projection: every build profile mapped onto its

/// Renders Wind's `Profiles.ts` projection: every build profile mapped onto its
/// preset shape.
pub fn Fn() -> String {
	let Source = "Common::Domain::Route::Routes";

	let mut Out = String::new();

	Out.push_str(&Header::Fn(
		"Wind/Source/Configuration/Route/Value/Profiles.ts",
		"build profile -> route shape mapping.",
		Source,
		"Configuration/Route/Value/Profiles",
	));

	Out.push_str(crate::Generated::TS_Container_Import);

	Out.push_str("import type MappingRow from \"../Contract/MappingRow.js\";\n\n");

	Out.push_str("/** Typed body of one route profile row: the flat wire key `Profile` stays verbatim. */\n");

	Out.push_str("export interface RouteRowBody extends MappingRow {\n\treadonly Profile: string;\n}\n\n");

	Out.push_str(Kind_Block::Fn());

	Out.push_str(&Origin_Line::Fn(Source));

	Out.push_str("/** Canonical route profile rows: `RouteProfile:<Profile>` with the profile shape body. */\n");

	Out.push_str("export const ProfileRows: readonly RouteRow[] = [\n");

	for (Profile, Preset) in super::super::Profiles::Const {
		if let Some(Shape) = Routes::Preset_Shape::Fn(Preset) {
			let mut Body = String::new();

			if let Some(Literal) = Axes_Literal::Fn(Shape.Axes) {
				let _ = write!(Body, "Axes: {{ {} }}, ", Literal);
			}

			let _ = write!(
				Body,
				"Compile: {}, ExtensionHost: \"{}\", Profile: \"{}\", Shell: \"{}\", Transport: \"{}\", Workbench: \"{}\"",
				Compile_Array::Fn(Shape.Compile.as_slice()),
				Quote::Fn(Shape.ExtensionHost),
				Quote::Fn(Profile),
				Quote::Fn(Shape.Shell),
				Quote::Fn(Shape.Transport),
				Quote::Fn(Shape.Workbench)
			);

			let _ = write!(
				Out,
				"\tCreateRouteRow(\"RouteProfile:{}\", {{ {} }}, {}),\n",
				Quote::Fn(Profile),
				Body,
				Context_Slot::Fn(Profile, "RouteProfile", "")
			);
		}
	}

	Out.push_str("];\n\n");

	Out.push_str("/** Flat wire keys (profile names) mapped verbatim to canonical rows. */\n");

	Out.push_str("export const Profiles: Readonly<Record<string, RouteRow>> = Object.fromEntries(\n\tProfileRows.map((Row): [string, RouteRow] => [Row.Body.Profile, Row]),\n);\n\nexport default Profiles;\n");

	Out
}

use super::super::Routes;
use std::fmt::Write as _;

use super::Support::Text::{Quote, Axes_Literal, Header, Origin_Line, Kind_Block, Compile_Array, Context_Slot};
