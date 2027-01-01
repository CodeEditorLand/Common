/**
 * # Common/TypeScript/Interface/Ontology/Registry: TypeRegistry view over descriptors and TypeGraph Notice/Link graph.
 *
 * @module Interface/Ontology/Registry
 *
 * ## Contract
 *
 * - Mirrors Rust Carrier::Ontology::Registry: TypeRegistry =
 *   Container<TypeRegistryKind> is the ONE typed registry view over
 *   TypeDescriptor rows keyed by TypeID (ordered map, no parallel table or
 *   duplicate index); TypeGraph = Container<TypeGraphKind> is the Notice/Link
 *   graph over descriptors with typed Descriptors nodes and Relations edges.
 * - Outgoing/Incoming are derived indexes over Relations (no stored adjacency copy).
 */

import type { Container, Kind, NoFacets } from "../Container.js";
import type { TypeDescriptor } from "./Descriptor.js";
import type { TypeID } from "./Identity.js";
import type { TypeRelationRow } from "./Relations.js";

/** Typed body row of one TypeRegistry Container: descriptors keyed by TypeID. */
export interface TypeRegistryBody {
	readonly RegistryID: string;

	readonly Name: string;

	readonly Descriptors: ReadonlyMap<TypeID, TypeDescriptor>;
}

/** Kind of the canonical TypeRegistry view. */
export interface TypeRegistryKind extends Kind {
	readonly Body: TypeRegistryBody;

	readonly Name: "TypeRegistry";

	readonly Facets: NoFacets;
}

/** Canonical type registry view: Container<TypeRegistryKind>. */
export type TypeRegistry = Container<TypeRegistryKind>;

/** Typed body row of one TypeGraph Container: descriptor nodes and relation edges. */
export interface TypeGraphBody {
	readonly Descriptors: readonly TypeDescriptor[];

	readonly Relations: readonly TypeRelationRow[];
}

/** Kind of the canonical TypeGraph Notice/Link graph. */
export interface TypeGraphKind extends Kind {
	readonly Body: TypeGraphBody;

	readonly Name: "TypeGraph";

	readonly Facets: NoFacets;
}

/** Canonical type graph: Container<TypeGraphKind>. */
export type TypeGraph = Container<TypeGraphKind>;
