/**
 * # Common/TypeScript/Interface/Container/Placeholder: typed hole for an expected unresolved Entity.
 *
 * @module Interface/Container/Placeholder
 *
 * ## Contract
 *
 * - Placeholder = Container<PlaceholderKind>; PlaceholderFields carries Slot,
 *   Expected, ExpectedContainer, State (PlaceholderState), Resolution, Fallback,
 *   Required, Cardinality, Constraints, Origin, Provenance.
 * - States: Reserved, Planned, Missing, Stub, Unresolved, Deferred,
 *   FallbackOnly, Resolved. A Placeholder is countable as 1 C and is not a Link;
 *   gates count unresolved placeholders as Missing/Stub.
 * - Absence law L7: Option<Value> for optional value fields; Placeholder for an
 *   expected unresolved Entity; Status Missing/Stub for existing rows; Links
 *   resolve to existing EntityID with no null target.
 *
 * ## Limits
 *
 * - Type declarations only; CreatePlaceholder lives in Function/Container.ts.
 */

import type { Container } from "./Container.js";
import type { Kind, NoFacets } from "./Kind.js";

/** Closed placeholder lifecycle state. */
export type PlaceholderState =
	| "Reserved"
	| "Planned"
	| "Missing"
	| "Stub"
	| "Unresolved"
	| "Deferred"
	| "FallbackOnly"
	| "Resolved";

/** Closed PlaceholderState labels in stable order. */
export const PlaceholderState: {
	readonly Reserved: "Reserved";

	readonly Planned: "Planned";

	readonly Missing: "Missing";

	readonly Stub: "Stub";

	readonly Unresolved: "Unresolved";

	readonly Deferred: "Deferred";

	readonly FallbackOnly: "FallbackOnly";

	readonly Resolved: "Resolved";

	readonly All: readonly PlaceholderState[];
} = {
	All: [
		"Reserved",

		"Planned",

		"Missing",

		"Stub",

		"Unresolved",

		"Deferred",

		"FallbackOnly",

		"Resolved",
	],

	Deferred: "Deferred",

	FallbackOnly: "FallbackOnly",

	Missing: "Missing",

	Planned: "Planned",

	Reserved: "Reserved",

	Resolved: "Resolved",

	Stub: "Stub",

	Unresolved: "Unresolved",
};

/** Typed Placeholder row fields. */
export interface PlaceholderFields {
	readonly Slot: string;

	readonly Expected: string;

	readonly ExpectedContainer: string;

	readonly State: PlaceholderState;

	readonly Resolution: string;

	readonly Fallback: string;

	readonly Required: boolean;

	readonly Cardinality: string;

	readonly Constraints: readonly string[];

	readonly Origin: string;

	readonly Provenance: string;
}

/** Kind of one Placeholder row. */
export interface PlaceholderKind extends Kind {
	readonly Body: PlaceholderFields;

	readonly Name: "Placeholder";

	readonly Facets: NoFacets;
}

/** Typed hole for an expected unresolved Entity; countable as 1 C. */
export type Placeholder<
	ExpectedContainer extends Kind = Kind,
	ExpectedNotice extends Kind = Kind,
> = Container<PlaceholderKind> & {
	readonly ExpectedContainerKind?: ExpectedContainer;

	readonly ExpectedNoticeKind?: ExpectedNotice;
};

/** Unresolved placeholder states counted as Missing/Stub by gates. */
export const UnresolvedPlaceholderStates: readonly PlaceholderState[] = [
	"Missing",

	"Stub",

	"Unresolved",
];
