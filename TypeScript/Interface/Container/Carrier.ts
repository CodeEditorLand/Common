/**
 * # Common/TypeScript/Interface/Container/Carrier: typed semantic carrier family and Universe root.
 *
 * @module Interface/Container/Carrier
 *
 * ## Contract
 *
 * - Carrier<S: Sort> is the semantic carrier family: the underlying typed set
 *   for each sort S (Schema, Value, Entity, Ref, Graph, Quantity, Operation,
 *   Effect, Process, Universe).
 * - Carrier<EntitySort> = Entity; Carrier itself is the typed set, not a Container.
 * - Universe = Carrier<UniverseSort> / Container<UniverseKind> root algebra;
 *   holds the carrier family, Graph, Schema, Mechanisms, Connectors,
 *   Projections, Boundaries and Store; excludes itself from its member set.
 * - Term<EntitySort> is syntax: Record(Container) | Rel(Link) |
 *   Decoration(Facet/Channel) | Hole(Placeholder) | Atom(...); interpretation
 *   maps Term to Carrier.
 *
 * ## Limits
 *
 * - Type declarations only; runtime Universe helpers live in Function/Container.ts.
 */

import type { Atom } from "./Atom.js";
import type { Container, ContainerRef } from "./Container.js";
import type { Entity } from "./Entity.js";
import type { ContainerGraph } from "./Graph.js";
import type { Kind, NoFacets } from "./Kind.js";
import type { ContainerQuantity } from "./Measurement.js";

/** Sort indexes carriers. */
export type Sort =
	| "Schema"
	| "Value"
	| "Entity"
	| "Ref"
	| "Graph"
	| "Quantity"
	| "Operation"
	| "Effect"
	| "Process"
	| "Universe";

/** Entity sort marker. */
export type EntitySort = "Entity";

/** Universe sort marker. */
export type UniverseSort = "Universe";

/** Typed body of the Universe root algebra. */
export interface UniverseFields {
	readonly CarrierFamily: readonly Sort[];

	readonly Graph: ContainerGraph;

	readonly Schema: Container<Kind>;

	readonly Mechanisms: readonly Entity[];

	readonly Connectors: readonly Entity[];

	readonly Projections: readonly Entity[];

	readonly Boundaries: readonly Entity[];

	readonly Store: Container<Kind>;

	readonly Members: readonly Entity[];
}

/** Kind of the Universe root algebra. */
export interface UniverseKind extends Kind {
	readonly Body: UniverseFields;

	readonly Name: "Universe";

	readonly Facets: NoFacets;
}

/** Universe root algebra: holds the carrier family and excludes itself from Members. */
export type Universe = Container<UniverseKind>;

/** Carrier family indexed by Sort. */
export interface CarrierMap {
	readonly Schema: Container<Kind>;

	readonly Value: Atom;

	readonly Entity: Entity;

	readonly Ref: ContainerRef;

	readonly Graph: ContainerGraph;

	readonly Quantity: ContainerQuantity;

	readonly Operation: unknown;

	readonly Effect: unknown;

	readonly Process: unknown;

	readonly Universe: Universe;
}

/** Typed semantic carrier for one sort. */
export type Carrier<S extends Sort> = CarrierMap[S];

/** Term syntax: interpretation maps Term to Carrier. */
export type Term<S extends Sort = "Entity"> =
	| { readonly Kind: "Record"; readonly Container: Container<Kind> }
	| { readonly Kind: "Rel"; readonly Link: Container<Kind> }
	| { readonly Kind: "Decoration"; readonly Entity: Entity }
	| { readonly Kind: "Hole"; readonly Placeholder: Entity }
	| { readonly Kind: "Atom"; readonly Atom: Atom }
	| { readonly Kind: "Carrier"; readonly Value: Carrier<S> };
