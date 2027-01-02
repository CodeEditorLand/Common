//! # Route::Project::RoutePolicies: Renders Cocoon's `RoutePolicies.ts` projection.

/// Renders Cocoon's `RoutePolicies.ts` projection.
pub fn Fn() -> String {
	let Source = "Common::Domain::Route::Routes";

	let mut Out = String::new();

	Out.push_str(&Header::Fn(
		"Cocoon/Source/Configuration/Route/Value/RoutePolicies.ts",
		"every named route and its policy row.",
		Source,
		"Configuration/Route/Value/RoutePolicies",
	));

	Out.push_str(crate::Generated::TS_Container_Import);

	Out.push_str("import type RelayPolicy from \"../Interface/RelayPolicy.js\";\n\n");

	for Binding in Policy_Bindings::Fn() {
		let _ = write!(Out, "import {} from \"./{}.js\";\n\n", Binding, Binding);
	}

	Out.push_str("/** Typed body of one route policy row: the flat wire key `Name` stays verbatim. */\n");

	Out.push_str("export interface RouteRowBody {\n\treadonly Name: string;\n\n\treadonly Policy: RelayPolicy;\n}\n\n");

	Out.push_str(Kind_Block::Fn());

	Out.push_str(&Origin_Line::Fn(Source));

	Out.push_str(&Policy_Rules_Block::Fn());

	Out.push_str("/** Canonical route policy rows: `RoutePolicy:<Name>` with the relay policy binding body. */\n");

	Out.push_str("export const RoutePolicyRows: readonly RouteRow[] = [\n");

	for (Name, Policy) in Routes::Rows::Fn() {
		if let Some(Row) = Routes::Find::Fn(Name) {
			let _ = write!(Out, "\t// {}: {}\n", Name, Row.Title);
		} else if let Some(Row) = Routes::Find_Named::Fn(Name) {
			if Row.Base.is_empty() {
				let _ = write!(Out, "\t// {}: route preset\n", Name);
			} else {
				let _ = write!(Out, "\t// {}: route alias -> {}\n", Name, Row.Base);
			}
		}

		let _ = write!(
			Out,
			"\tCreateRouteRow(\"RoutePolicy:{}\", {{ Name: \"{}\", Policy: {} }}, {{ Origin: RouteOrigin, Rule: PolicyRules.{} }}),\n",
			Quote::Fn(Name),
			Quote::Fn(Name),
			Policy_Binding::Fn(Policy),
			Policy_Key::Fn(Policy)
		);
	}

	Out.push_str("];\n\n");

	Out.push_str("/** Flat wire keys (route names) mapped verbatim to canonical rows. */\n");

	Out.push_str("export const RoutePolicies: Readonly<Record<string, RouteRow>> = Object.fromEntries(\n\tRoutePolicyRows.map((Row): [string, RouteRow] => [Row.Body.Name, Row]),\n);\n\nexport default RoutePolicies;\n");

	Out
}

use super::super::Routes;
use super::Support::Text::{Quote, Header, Origin_Line, Kind_Block};
use std::fmt::Write as _;

use super::Support::Policy::{Policy_Binding, Policy_Bindings, Policy_Key, Policy_Rules_Block};
