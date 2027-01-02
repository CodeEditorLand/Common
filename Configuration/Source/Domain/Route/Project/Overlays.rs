//! # Route::Project::Overlays: Renders Wind's `Overlays.ts` projection: every `.env.Land.*` overlay mapped

/// Renders Wind's `Overlays.ts` projection: every `.env.Land.*` overlay mapped
/// onto its flavor/tier delta.
pub fn Fn() -> String {
	let Source = "Common::Domain::Route::Routes";

	let mut Out = String::new();

	Out.push_str(&Header::Fn(
		"Wind/Source/Configuration/Route/Value/Overlays.ts",
		"`.env.Land.*` overlays to flavor/tier deltas.",
		Source,
		"Configuration/Route/Value/Overlays",
	));

	Out.push_str(crate::Generated::TS_Container_Import);

	Out.push_str("import type MappingRow from \"../Contract/MappingRow.js\";\n\n");

	Out.push_str("/** Typed body of one overlay row: the flat wire key `Name` stays verbatim. */\n");

	Out.push_str("export interface RouteRowBody extends MappingRow {\n\treadonly Name: string;\n}\n\n");

	Out.push_str(Kind_Block::Fn());

	Out.push_str(&Origin_Line::Fn(Source));

	Out.push_str("/** Canonical overlay rows: `RouteOverlay:<Name>` with the flavor/tier delta body. */\n");

	Out.push_str("export const OverlayRows: readonly RouteRow[] = [\n");

	for Row in super::super::Overlays::Const {
		let Flavor: Vec<String> = Row
			.Flavor
			.iter()
			.map(|Each| format!("\"{}\"", Quote::Fn(Each)))
			.collect();

		let mut Parts: Vec<String> = vec![
			format!("Flavor: [{}]", Flavor.join(", ")),
			format!("Name: \"{}\"", Quote::Fn(Row.Name)),
		];

		if !Row.ProductFlavor.is_empty() {
			Parts.push(format!("ProductFlavor: \"{}\"", Quote::Fn(Row.ProductFlavor)));
		}

		if !Row.Tiers.is_empty() {
			let Tiers: Vec<String> = Row
				.Tiers
				.iter()
				.map(|(Name, Value)| format!("{}: \"{}\"", Key::Fn(Name), Quote::Fn(Value)))
				.collect();

			Parts.push(format!("Tiers: {{ {} }}", Tiers.join(", ")));
		}

		let Body = Parts.join(", ");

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

use super::Support::Text::{Quote, Key, Header, Origin_Line, Kind_Block};
