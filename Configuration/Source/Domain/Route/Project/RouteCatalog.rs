//! # Route::Project::RouteCatalog: Renders Wind's `RouteCatalog.ts` projection.

/// Renders Wind's `RouteCatalog.ts` projection.
pub fn Fn() -> String {
	let Source = "Common::Domain::Route::Routes";

	let mut Out = String::new();

	let mut Rows: Vec<&Routes::Descriptor::Struct> =
		Routes::Const::Const.iter().filter(|Each| !Each.ID.contains('-')).collect();

	Rows.sort_by_key(|Each| Each.ID);

	let Count = Rows.len();

	let Max = Rows
		.iter()
		.filter_map(|Each| Each.ID.strip_prefix('R'))
		.filter_map(|Rest| Rest.parse::<u32>().ok())
		.max()
		.unwrap_or(0);

	let Summary = format!("the R1-R{} route catalog mapped onto route shapes.", Max);

	Out.push_str(&Header::Fn(
		"Wind/Source/Configuration/RouteCatalog/Value/RouteCatalog.ts",
		&Summary,
		Source,
		"Configuration/RouteCatalog/Value/RouteCatalog",
	));

	Out.push_str(crate::Generated::TS_Container_Import);

	Out.push_str("import type CatalogEntry from \"../Type/CatalogEntry.js\";\n\n");

	Out.push_str("/** Typed body of one route-catalog row: the flat wire key `ID` stays verbatim. */\n");

	Out.push_str("export interface RouteRowBody {\n\treadonly ID: string;\n\n\treadonly Notes: string;\n\n\treadonly Shape: CatalogEntry[\"Shape\"];\n\n\treadonly Axes?: CatalogEntry[\"Axes\"];\n\n\treadonly Status: CatalogEntry[\"Status\"];\n\n\treadonly Title: string;\n}\n\n");

	Out.push_str(Kind_Block::Fn());

	Out.push_str(&Origin_Line::Fn(Source));

	let _ = write!(
		Out,
		"/** Canonical route-catalog rows ({} numbered routes): `RouteCatalog:<ID>` with the catalog body. */\n",
		Count
	);

	Out.push_str("export const RouteCatalogRows: readonly RouteRow[] = [\n");

	for Row in Rows {
		let mut Body = String::new();

		if let Some(Literal) = Axes_Literal::Fn(Row.Axes) {
			let _ = write!(Body, "Axes: {{ {} }}, ", Literal);
		}

		let _ = write!(
			Body,
			"ID: \"{}\", Notes: \"{}\", Shape: {{ Compile: {}, ExtensionHost: \"{}\", Shell: \"{}\", Transport: \"{}\", Workbench: \"{}\" }}, Status: \"{}\", Title: \"{}\"",
			Quote::Fn(Row.ID),
			Quote::Fn(Row.Notes),
			Compile_Array::Fn(Row.Compile),
			Quote::Fn(Row.ExtensionHost),
			Quote::Fn(Row.Shell),
			Quote::Fn(Row.Transport),
			Quote::Fn(Row.Workbench),
			Quote::Fn(Row.Status),
			Quote::Fn(Row.Title)
		);

		let _ = write!(
			Out,
			"\tCreateRouteRow(\"RouteCatalog:{}\", {{ {} }}, {{ Origin: RouteOrigin }}),\n",
			Quote::Fn(Row.ID),
			Body
		);
	}

	Out.push_str("];\n\n");

	Out.push_str("/** Flat wire keys (route ids) mapped verbatim to canonical rows. */\n");

	Out.push_str("export const RouteCatalog: Readonly<Record<string, RouteRow>> = Object.fromEntries(\n\tRouteCatalogRows.map((Row): [string, RouteRow] => [Row.Body.ID, Row]),\n);\n\nexport default RouteCatalog;\n");

	Out
}

use super::super::Routes;
use std::fmt::Write as _;

use super::Support::Text::{Quote, Axes_Literal, Header, Origin_Line, Kind_Block, Compile_Array};
