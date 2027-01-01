/**
 * # Common/TypeScript/Interface/Ontology/Descriptor: TypeDescriptor row and typed field/slot descriptors.
 *
 * @module Interface/Ontology/Descriptor
 *
 * ## Contract
 *
 * - Mirrors Rust Carrier::Ontology::Descriptor: TypeDescriptor =
 *   Container<TypeDescriptorKind> is the universal Container row viewed as a
 *   type descriptor: TypeID is the NoticeID/EntityID identity, Name the
 *   canonical name, Family/Category/MetaType the closed classification,
 *   Roles/Capabilities the multi-valued profile, Parents the typed parent
 *   identities (no inheritance tree), Aliases canonical aliases, Fields/Slots
 *   typed field and slot descriptors, Relations typed TypeRelationRow rows,
 *   Module/Source provenance labels; typed Facets live on the Container Facets
 *   slot (never a stringly Record<string, string>).
 * - TypeField is one typed field { Name, Type, Role, Required,
 *   Cardinality, Facet }; SlotDescriptor is one typed slot { Slot, Type,
 *   Required, Cardinality, Facet } where Slot is the closed core slot family.
 * - TypeDescriptorKind is the Kind schema; no separate descriptor root exists.
 */

import type { Container, Facets, Kind, NoticeFacet } from "../Container.js";
import type { Capability } from "./Capabilities.js";
import type {
	MetaType,
	TypeCategory,
	TypeFamily,
	TypeRole,
} from "./Classification.js";
import type { TypeID } from "./Identity.js";
import type { TypeRelationRow } from "./Relations.js";

/** Closed core slot family: the type-level positions a Kind binds and a Container carries. */
export type Slot =
	| "Identity"
	| "Body"
	| "Status"
	| "Authority"
	| "Rule"
	| "Origin"
	| "Measure"
	| "Context"
	| "Channel"
	| "Link"
	| "Ability"
	| "View"
	| "Store"
	| "Layout"
	| "Wire"
	| "Shape"
	| "Facets"
	| "Name"
	| "Field"
	| "Relation"
	| "Member";

/** Closed Slot labels in stable order. */
export const Slot: {
	readonly Identity: "Identity";

	readonly Body: "Body";

	readonly Status: "Status";

	readonly Authority: "Authority";

	readonly Rule: "Rule";

	readonly Origin: "Origin";

	readonly Measure: "Measure";

	readonly Context: "Context";

	readonly Channel: "Channel";

	readonly Link: "Link";

	readonly Ability: "Ability";

	readonly View: "View";

	readonly Store: "Store";

	readonly Layout: "Layout";

	readonly Wire: "Wire";

	readonly Shape: "Shape";

	readonly Facets: "Facets";

	readonly Name: "Name";

	readonly Field: "Field";

	readonly Relation: "Relation";

	readonly Member: "Member";

	readonly All: readonly Slot[];
} = {
	Ability: "Ability",

	All: [
		"Identity",

		"Body",

		"Status",

		"Authority",

		"Rule",

		"Origin",

		"Measure",

		"Context",

		"Channel",

		"Link",

		"Ability",

		"View",

		"Store",

		"Layout",

		"Wire",

		"Shape",

		"Facets",

		"Name",

		"Field",

		"Relation",

		"Member",
	],

	Authority: "Authority",

	Body: "Body",

	Channel: "Channel",

	Context: "Context",

	Facets: "Facets",

	Field: "Field",

	Identity: "Identity",

	Layout: "Layout",

	Link: "Link",

	Measure: "Measure",

	Member: "Member",

	Name: "Name",

	Origin: "Origin",

	Relation: "Relation",

	Rule: "Rule",

	Shape: "Shape",

	Status: "Status",

	Store: "Store",

	View: "View",

	Wire: "Wire",
};

/** One typed field of a TypeDescriptor. */
export interface TypeField {
	readonly Name: string;

	readonly Type: TypeID;

	readonly Role: TypeRole;

	readonly Required: boolean;

	readonly Cardinality: number;

	readonly Facet: NoticeFacet;
}

/** One typed slot descriptor: a closed core slot bound to a referenced type. */
export interface SlotDescriptor {
	readonly Slot: Slot;

	readonly Type: TypeID;

	readonly Required: boolean;

	readonly Cardinality: number;

	readonly Facet: NoticeFacet;
}

/** Typed body row of one TypeDescriptor Container. */
export interface TypeDescriptorRow {
	readonly TypeID: TypeID;

	readonly Name: string;

	readonly Family: TypeFamily;

	readonly Category: TypeCategory;

	readonly MetaType: MetaType;

	readonly Roles: readonly TypeRole[];

	readonly Capabilities: readonly Capability[];

	readonly Parents: readonly TypeID[];

	readonly Aliases: readonly string[];

	readonly Fields: readonly TypeField[];

	readonly Slots: readonly SlotDescriptor[];

	readonly Relations: readonly TypeRelationRow[];

	readonly Module: string;

	readonly Source: string;
}

/** Kind schema of one TypeDescriptor Container row. */
export interface TypeDescriptorKind extends Kind {
	readonly Body: TypeDescriptorRow;

	readonly Name: "TypeDescriptor";

	readonly Facets: Facets;
}

/** Canonical TypeDescriptor Container row; TypeID is the row NoticeID. */
export type TypeDescriptor = Container<TypeDescriptorKind>;
