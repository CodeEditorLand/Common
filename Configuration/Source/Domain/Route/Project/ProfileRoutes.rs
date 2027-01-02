//! # Route::Project::ProfileRoutes: Renders Wind's `ProfileRoutes.ts` projection: every build profile mapped

/// Renders Wind's `ProfileRoutes.ts` projection: every build profile mapped
/// onto its representative route id.
pub fn Fn() -> String {
	let Source = "Common::Domain::Route::Routes";

	let mut Out = String::new();

	Out.push_str(&Header::Fn(
		"Wind/Source/Configuration/Route/Value/ProfileRoutes.ts",
		"route id each build profile resolves to.",
		Source,
		"Configuration/Route/Value/ProfileRoutes",
	));

	Out.push_str(crate::Generated::TS_Container_Import);

	Out.push_str("/** Typed body of one profile route row: the flat wire key `Profile` stays verbatim. */\n");

	Out.push_str("export interface RouteRowBody {\n\treadonly Profile: string;\n\n\treadonly RouteID: string;\n}\n\n");

	Out.push_str(Kind_Block::Fn());

	Out.push_str(&Origin_Line::Fn(Source));

	Out.push_str("/** Canonical profile route rows: `ProfileRoute:<Profile>` mapped to its representative route id. */\n");

	Out.push_str("export const ProfileRouteRows: readonly RouteRow[] = [\n");

	for (Profile, Preset) in super::super::Profiles::Const {
		let Body = format!(
			"Profile: \"{}\", RouteID: \"{}\"",
			Quote::Fn(Profile),
			Quote::Fn(Routes::Representative_Of::Fn(Preset))
		);

		let _ = write!(
			Out,
			"\tCreateRouteRow(\"ProfileRoute:{}\", {{ {} }}, {}),\n",
			Quote::Fn(Profile),
			Body,
			Context_Slot::Fn(Profile, "ProfileRoute", "")
		);
	}

	Out.push_str("];\n\n");

	Out.push_str("/** Flat wire keys (profile names) mapped verbatim to canonical rows. */\n");

	Out.push_str("export const ProfileRoutes: Readonly<Record<string, RouteRow>> = Object.fromEntries(\n\tProfileRouteRows.map((Row): [string, RouteRow] => [Row.Body.Profile, Row]),\n);\n\nexport default ProfileRoutes;\n");

	Out
}

use super::super::Routes;
use std::fmt::Write as _;

use super::Support::Text::{Quote, Header, Origin_Line, Kind_Block, Context_Slot};
