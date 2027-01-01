/**
 * # Common/TypeScript/Interface/Container/Graph: stratified typed graph view over Containers and Links.
 *
 * @module Interface/Container/Graph
 *
 * ## Contract
 *
 * - Graph = (Set<ContainerRef>, Set<LinkRef>, acyclic Contains/PartOf, indexed
 *   views); Members/Children is derived from Contains/PartOf links (L9 single
 *   graph source) and closure/impact/coverage are derived.
 * - Links resolve to existing EntityID (L2/L7); no parallel child-list model.
 *
 * ## Limits
 *
 * - Type-only; CreateContainerGraph lives in Function/Container.ts.
 */

import type { Entity } from "./Entity.js";
import type { RelationMarker } from "./Kind.js";
import type { Link } from "./Link.js";

/** Stratified typed graph over Entities and Links. */
export interface ContainerGraph {
	/** Entities keyed by NoticeID/EntityID. */
	readonly Entities: ReadonlyMap<string, Entity>;

	/** Links keyed by NoticeID. */
	readonly Links: ReadonlyMap<string, Link>;

	/** Resolve one entity by identity. */
	Resolve(ContainerID: string): Entity | undefined;

	/** Members view derived from Contains/PartOf Links. */
	Members(ContainerID: string): readonly Entity[];

	/** Children alias of Members (derived, never stored twice). */
	Children(ContainerID: string): readonly Entity[];

	/** Derived closure over one relation marker. */
	Closure(
		Relation: RelationMarker,

		ContainerID: string,
	): readonly Entity[];
}
