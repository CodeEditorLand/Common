//! # Common::ObjectOwnership::Render: render the generated Rust and TypeScript projections
//!
//! ## Contract
//!
//! - `Rust()`: renders the typed Rust constant projection
//!   `Element/Common/Configuration/Source/Generated/ObjectOwnership.rs` from
//!   `Table::Rows`.
//! - `TypeScript()`: renders the typed TypeScript contract, key/DOM helpers
//!   and DOM-handle audit
//!   `Element/Common/TypeScript/Generated/ObjectOwnership.ts` from
//!   `Table::Rows`.
//! - Both renderers are deterministic and depend only on the authored table,
//!   so `Maintain Codegen ObjectOwnership` and the `object-ownership` validator
//!   compare the same bytes.
//!
//! ## Limits
//!
//! - Rendering does not validate the table; callers run `Validate::Table`
//!   first. It does not read the runtime registries; the generator and
//!   validator check their paths and symbols against the repository root.

use super::{
	Row::Row,
	Table::Rows,
};

/// Renders the generated Rust projection.
pub fn Rust() -> String {
	let mut Output = String::from(
		"//! # ObjectOwnership: generated per-object ownership family constants\n//!\n//! Projected from `Common::ObjectOwnership::Table` by `Maintain Codegen ObjectOwnership`;\n//! consume through `Common::Generated::ObjectOwnership`. Do not edit by hand.\n\n",
	);

	for Row in Rows {
		Output.push_str(&format!(
			"/// `{}` owned by {}; registration {}; disposal {}; DOM prefix `{}`.\npub const {}:&str = {:?};\n\n",
			Row.Family.As_Str(),
			Row.Authority,
			Row.Registration.As_Str(),
			Row.Disposal.As_Str(),
			Row.Dom_Prefix,
			Row.Symbol,
			Row.Family.As_Str()
		));
	}

	Output.push_str(&format!(
		"/// Number of object-ownership family rows.\npub const Count:usize = {};\n",
		Rows.len()
	));

	Output
}

/// Escapes text for a double-quoted TypeScript string literal.
fn Escape_TypeScript(Text:&str) -> String {
	let mut Output = String::with_capacity(Text.len());

	for Character in Text.chars() {
		match Character {
			'\\' => Output.push_str("\\\\"),

			'"' => Output.push_str("\\\""),

			'\n' => Output.push_str("\\n"),

			'\r' => Output.push_str("\\r"),

			'\t' => Output.push_str("\\t"),

			Other => Output.push(Other),
		}
	}

	Output
}

/// One rendered TypeScript row literal.
fn TypeScript_Row(Row:&Row) -> String {
	let Registries:Vec<String> = Row
		.Runtime_Registries
		.iter()
		.map(|Registry| {
			format!(
				"{{ Path: \"{}\", Symbol: \"{}\", Role: \"{}\" }}",
				Escape_TypeScript(Registry.Path),
				Escape_TypeScript(Registry.Symbol),
				Escape_TypeScript(Registry.Role)
			)
		})
		.collect();

	format!(
		"\t{{ Family: \"{}\", Symbol: \"{}\", IdShape: \"{}\", Registration: \"{}\", Disposal: \"{}\", OwnerRole: \"{}\", Authority: \"{}\", RuntimeRegistries: [{}], DomPrefix: \"{}\", DomAttribute: \"{}\", Docs: \"{}\" }},",
		Row.Family.As_Str(),
		Escape_TypeScript(Row.Symbol),
		Row.Id_Shape.As_Str(),
		Row.Registration.As_Str(),
		Row.Disposal.As_Str(),
		Row.Owner_Role.As_Str(),
		Escape_TypeScript(Row.Authority),
		Registries.join(", "),
		Escape_TypeScript(Row.Dom_Prefix),
		Escape_TypeScript(Row.Dom_Attribute),
		Escape_TypeScript(Row.Docs)
	)
}

const TypeScriptPreamble:&str = r#"/**
 * # ObjectOwnership: generated per-object ownership family contract
 *
 * Projected from `Common::ObjectOwnership::Table` by `Maintain Codegen ObjectOwnership`.
 * Do not edit by hand.
 */

export type ObjectOwnershipFamily =
	| "status-item"
	| "scm-provider"
	| "command"
	| "webview"
	| "terminal"
	| "test"
	| "debug"
	| "language-provider";

export type ObjectOwnershipIdShape =
	| "StableIdentifier"
	| "NumericHandle"
	| "Mixed";

export type ObjectOwnershipRegistration = "Exclusive" | "Upsert";

export type ObjectOwnershipDisposal =
	| "Explicit"
	| "OwnerScope"
	| "SessionScope";

export type ObjectOwnershipOwnerRole =
	| "Extension"
	| "StockRenderer"
	| "Mountain"
	| "Core"
	| "Test";

export interface ObjectOwnershipRuntimeRegistry {
	readonly Path: string;

	readonly Symbol: string;

	readonly Role: string;
}

export interface ObjectOwnershipRow {
	readonly Family: ObjectOwnershipFamily;

	readonly Symbol: string;

	readonly IdShape: ObjectOwnershipIdShape;

	readonly Registration: ObjectOwnershipRegistration;

	readonly Disposal: ObjectOwnershipDisposal;

	readonly OwnerRole: ObjectOwnershipOwnerRole;

	readonly Authority: string;

	readonly RuntimeRegistries: readonly ObjectOwnershipRuntimeRegistry[];

	readonly DomPrefix: string;

	readonly DomAttribute: string;

	readonly Docs: string;
}

export const ObjectOwnershipRows: readonly ObjectOwnershipRow[] = [
"#;

const TypeScriptSuffix:&str = r#"];
"#;

const TypeScriptHelpers:&str = r#"
export const ObjectOwnershipRowOf = (
	Family: ObjectOwnershipFamily,
): ObjectOwnershipRow | undefined =>
	ObjectOwnershipRows.find((Each) => Each.Family === Family);

export const ObjectOwnershipKey = (
	Family: ObjectOwnershipFamily,
	Id: string,
): string => `${Family}:${Id}`;

export const ObjectOwnershipIdValid = (
	Family: ObjectOwnershipFamily,
	Id: string,
): boolean => {
	const Row = ObjectOwnershipRowOf(Family);

	if (!Row || Id.length === 0) return false;

	if (/[\s\/\\]/.test(Id) || /[\u0000-\u001f\u007f]/.test(Id)) return false;

	if (Row.IdShape === "NumericHandle") return /^[0-9]+$/.test(Id);

	return true;
};

export const ObjectOwnershipDomId = (
	Family: ObjectOwnershipFamily,
	Id: string,
): string | undefined => {
	const Row = ObjectOwnershipRowOf(Family);

	if (!Row || !ObjectOwnershipIdValid(Family, Id)) return undefined;

	return `${Row.DomPrefix}${Id}`;
};

export const ParseObjectOwnershipDomId = (
	Family: ObjectOwnershipFamily,
	DomId: string,
): string | undefined => {
	const Row = ObjectOwnershipRowOf(Family);

	if (!Row || !DomId.startsWith(Row.DomPrefix)) return undefined;

	const Id = DomId.slice(Row.DomPrefix.length);

	return ObjectOwnershipIdValid(Family, Id) ? Id : undefined;
};

export const ValidateObjectOwnershipDomId = (
	Family: ObjectOwnershipFamily,
	Id: string,
	DomId: string,
): boolean => ObjectOwnershipDomId(Family, Id) === DomId;

export interface ObjectOwnershipDomAudit {
	readonly Orphans: readonly string[];

	readonly Missing: readonly string[];

	readonly Duplicates: readonly string[];
}

export const AuditObjectOwnershipDomHandles = (
	Family: ObjectOwnershipFamily,
	Registered: readonly string[],
	Observed: readonly string[],
): ObjectOwnershipDomAudit => {
	const Row = ObjectOwnershipRowOf(Family);

	if (!Row) return { Orphans: [], Missing: [], Duplicates: [] };

	const Scoped = Observed.filter((Handle) =>
		Handle.startsWith(Row.DomPrefix),
	);

	const RegisteredSet = new Set(Registered);

	const Seen = new Map<string, number>();

	for (const Handle of Scoped) Seen.set(Handle, (Seen.get(Handle) ?? 0) + 1);

	const Orphans = [...Seen.keys()]
		.filter((Handle) => !RegisteredSet.has(Handle))
		.sort();

	const Missing = [...RegisteredSet]
		.filter((Handle) => !Seen.has(Handle))
		.sort();

	const Duplicates = [...Seen.entries()]
		.filter(([, Count]) => Count > 1)
		.map(([Handle]) => Handle)
		.sort();

	return { Orphans, Missing, Duplicates };
};
"#;

/// Renders the generated TypeScript projection.
pub fn TypeScript() -> String {
	let mut Output = String::from(TypeScriptPreamble);

	for Row in Rows {
		Output.push_str(&TypeScript_Row(Row));

		Output.push('\n');
	}

	Output.push_str(TypeScriptSuffix);

	Output.push_str(TypeScriptHelpers);

	Output
}
