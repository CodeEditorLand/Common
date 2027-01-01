/**
 * # Common/TypeScript/Interface/Container/Link: typed relations are Containers.
 *
 * @module Interface/Container/Link
 *
 * ## Contract
 *
 * - Link<R> = Container<RelationSubject<R>>; Edge<R> = Link<R>.
 * - RelationKind is the closed relation enum (RelationMarker); RelationSubject<R>
 *   is the generic link Kind marker (mirrors Rust Carrier::RelationSubject<R>).
 * - Links are themselves Containers/Entities with status/provenance/facets/
 *   channel; realized links must resolve to existing NoticeID/EntityID and
 *   never carry a null target (L7).
 *
 * ## Limits
 *
 * - Type declarations only; CreateLink and graph resolution live in Function/Container.ts.
 */

import type { Container } from "./Container.js";
import type { Kind, LinkFields, NoFacets, RelationMarker } from "./Kind.js";

export type { LinkFields, RelationMarker };

/** Closed relation enum alias of RelationMarker (mirrors Rust RelationKind::Enum). */
export type RelationKind = RelationMarker;

/** Kind marker of one typed relation row; the marker R is carried in the phantom Relation slot. */
export interface RelationSubject<
	R extends RelationMarker = RelationMarker,
> extends Kind {
	readonly Body: LinkFields;

	readonly Name: "Relation";

	readonly Facets: NoFacets;

	readonly Relation: R;
}

/** Typed relation join: Link<R> is the Container row for relation marker R. */
export type Link<R extends RelationMarker = RelationMarker> = Container<
	RelationSubject<R>
>;

/** Edge alias of Link. */
export type Edge<R extends RelationMarker = RelationMarker> = Link<R>;

/** Contains relation link. */
export type ContainsLink = Link<"Contains">;

/** PartOf relation link. */
export type PartOfLink = Link<"PartOf">;
