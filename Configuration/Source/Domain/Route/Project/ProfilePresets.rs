//! # Route::Project::ProfilePresets: Renders Cocoon's `ProfilePresets.ts` projection: every build profile mapped

/// Renders Cocoon's `ProfilePresets.ts` projection: every build profile mapped
/// onto its route preset.
pub fn Fn() -> String {
	let Source = "Common::Domain::Route::Profiles";

	let mut Out = String::new();

	Out.push_str(&Header::Fn(
		"Cocoon/Source/Configuration/Route/Value/ProfilePresets.ts",
		"build profile to route preset mapping.",
		Source,
		"Configuration/Route/Value/ProfilePresets",
	));

	Out.push_str(crate::Generated::TS_Container_Import);

	Out.push_str("/** Typed body of one profile preset row: the flat wire key `Profile` stays verbatim. */\n");

	Out.push_str("export interface RouteRowBody {\n\treadonly Profile: string;\n\n\treadonly Preset: string;\n}\n\n");

	Out.push_str(Kind_Block::Fn());

	Out.push_str(&Origin_Line::Fn(Source));

	Out.push_str("/** Canonical profile preset rows: `ProfilePreset:<Profile>` mapped to its route preset. */\n");

	Out.push_str("export const ProfilePresetRows: readonly RouteRow[] = [\n");

	for (Profile, Preset) in super::super::Profiles::Const {
		let Body = format!(
			"Profile: \"{}\", Preset: \"{}\"",
			Quote::Fn(Profile),
			Quote::Fn(Preset)
		);

		let _ = write!(
			Out,
			"\tCreateRouteRow(\"ProfilePreset:{}\", {{ {} }}, {{ Origin: RouteOrigin }}),\n",
			Quote::Fn(Profile),
			Body
		);
	}

	Out.push_str("];\n\n");

	Out.push_str("/** Flat wire keys (profile names) mapped verbatim to canonical rows. */\n");

	Out.push_str("export const ProfilePresets: Readonly<Record<string, RouteRow>> = Object.fromEntries(\n\tProfilePresetRows.map((Row): [string, RouteRow] => [Row.Body.Profile, Row]),\n);\n\nexport default ProfilePresets;\n");

	Out
}

use std::fmt::Write as _;

use super::Support::Text::{Quote, Header, Origin_Line, Kind_Block};
