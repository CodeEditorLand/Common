/**
 * # Common/TypeScript/Interface/Ontology/Relations: TypeRelation markers, typed relation rows and TypeLink<R>.
 *
 * @module Interface/Ontology/Relations
 *
 * ## Contract
 *
 * - Mirrors Rust Carrier::Ontology::Relations: TypeRelation is the canonical
 *   closed RelationMarker family (one closed relation family, no parallel
 *   taxonomy); TypeLink<R> = Link<R>; TypeEdge<R> = Link<R>; TypeLinkRow is
 *   LinkFields.
 * - TypeRelationRow is the typed descriptor-relation row { Source, Target,
 *   Relation, Label, Role, Cardinality, Required }; no stringly map.
 */

import {
	RelationMarker,
	type Link,
	type LinkFields,
	type RelationMarker as RelationMarkerType,
} from "../Container.js";
import type { TypeRole } from "./Classification.js";
import type { TypeID } from "./Identity.js";

/** Canonical type relation family alias of RelationMarker (single owner). */
export type TypeRelation = RelationMarkerType;

/** Canonical TypeRelation labels (same closed family as RelationMarker). */
export const TypeRelation = RelationMarker;

/** Inverse of a type relation when one exists. */
export const TypeRelationInverse: Partial<Record<TypeRelation, TypeRelation>> =
	{
		Contains: "PartOf",

		DerivedFrom: "Generates",

		Describes: "Issues",

		Generates: "DerivedFrom",

		Issues: "Describes",

		PartOf: "Contains",

		References: "RefersTo",

		RefersTo: "References",
	};

/** Whether one relation is a type-hierarchy relation. */
export const TypeHierarchyRelations: readonly TypeRelation[] = [
	"IsA",

	"InstanceOf",

	"DerivedFrom",

	"EquivalentTo",
];

/** Whether one relation is a containment relation. */
export const TypeContainmentRelations: readonly TypeRelation[] = [
	"Contains",

	"PartOf",
];

/** Typed descriptor-relation row: one outgoing relation of a TypeDescriptor. */
export interface TypeRelationRow {
	readonly Source: TypeID;

	readonly Target: TypeID;

	readonly Relation: TypeRelation;

	readonly Label: string;

	readonly Role: TypeRole;

	readonly Cardinality: number;

	readonly Required: boolean;
}

/** Canonical typed type-relation link: TypeLink<R> = Link<R>. */
export type TypeLink<R extends TypeRelation = TypeRelation> = Link<R>;

/** Canonical alias: TypeEdge<R> is TypeLink<R>. */
export type TypeEdge<R extends TypeRelation = TypeRelation> = TypeLink<R>;

/** Canonical link row body alias (LinkFields). */
export type TypeLinkRow = LinkFields;
