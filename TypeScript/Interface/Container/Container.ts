/**
 * # Common/TypeScript/Interface/Container/Container: the universal row/container constructor.
 *
 * @module Interface/Container/Container
 *
 * ## Contract
 *
 * - Container<Subject: Kind> is the universal record/container constructor;
 *   Notice<Subject> = Container<Subject> (alias/role) and Row<Subject> =
 *   Container<Subject>.
 * - The same value has two roles: Item in a parent Container (Notice/Item view)
 *   and Container of its slots/facets/links/members (Container view).
 * - Container is the most nestable type: it can contain Containers of any Kind
 *   including itself; logical nesting is rows plus Contains/PartOf Links and
 *   Members/Children is an indexed view over those links (no parallel child list).
 * - ContainerRef = Resolved(EntityID, TypeTag) | Inline(Atom) |
 *   Pending(PlaceholderID); Nest = Container<ContainerKind>.
 *
 * ## Limits
 *
 * - Type declarations only; runtime constructors live in Function/Container.ts.
 */

import type { Atom } from "./Atom.js";
import type {
	EntityID,
	Kind,
	NoFacets,
	NoticeID,
	NoticeStatus,
} from "./Kind.js";

/** The one universal record/container row; all concrete rows are aliases of this. */
export interface Container<
	Subject extends Kind = Kind,
	Body = Subject["Body"],
	Status = Subject["Status"],
	Authority = Subject["Authority"],
	Rule = Subject["Rule"],
	Origin = Subject["Origin"],
	Measure = Subject["Measure"],
	Context = Subject["Context"],
	Channel = Subject["Channel"],
	Link = Subject["Link"],
	Ability = Subject["Ability"],
	View = Subject["View"],
	Store = Subject["Store"],
	Layout = Subject["Layout"],
	Wire = Subject["Wire"],
	Shape = Subject["Shape"],
	Facets = Subject["Facets"],
> {
	/** Stable Container/Notice identity. */
	readonly NoticeID: NoticeID;

	/** Typed body row. */
	readonly Body: Body;

	/** Typed lifecycle status. */
	readonly Status: Status;

	/** Typed authority. */
	readonly Authority: Authority;

	/** Typed rule/policy slot. */
	readonly Rule: Rule;

	/** Typed origin/provenance slot. */
	readonly Origin: Origin;

	/** Typed measurement slot (Container is the unit of measurement). */
	readonly Measure: Measure;

	/** Typed context slot. */
	readonly Context: Context;

	/** Typed channel route/transport/delivery slot. */
	readonly Channel: Channel;

	/** Typed relation slot. */
	readonly Link: Link;

	/** Typed ability/capability slot. */
	readonly Ability: Ability;

	/** Typed view slot. */
	readonly View: View;

	/** Typed store slot. */
	readonly Store: Store;

	/** Typed layout slot. */
	readonly Layout: Layout;

	/** Typed wire/codec slot. */
	readonly Wire: Wire;

	/** Typed shape slot. */
	readonly Shape: Shape;

	/** Typed facet collection. */
	readonly Facets: Facets;
}

/** Notice alias/role of Container: the Item view of the same universal row. */
export type Notice<Subject extends Kind = Kind> = Container<Subject>;

/** Canonical generic typed row alias: Row<Subject> = Container<Subject>. */
export type Row<Subject extends Kind = Kind> = Container<Subject>;

/** Reference to one Container: resolved entity, inline atom or pending placeholder. */
export type ContainerRef =
	| {
			readonly Kind: "Resolved";

			readonly EntityID: EntityID;

			readonly TypeTag: string;
	  }
	| { readonly Kind: "Inline"; readonly Atom: Atom }
	| { readonly Kind: "Pending"; readonly PlaceholderID: string };

/** Typed body of one nested Container row. */
export interface ContainerFields {
	/** Members view over Contains/PartOf Links. */
	readonly Members: readonly ContainerRef[];
}

/** Kind of a nested Container row (Nest = Container<ContainerKind>). */
export interface ContainerKind extends Kind {
	readonly Body: ContainerFields;

	readonly Name: "Container";

	readonly Facets: NoFacets;
}

/** Nest: the most nestable Container row. */
export type Nest = Container<ContainerKind>;

/** Default Container identity prefix helper type. */
export type ContainerID = NoticeID;

/** Status slot alias re-export. */
export type ContainerRowStatus = NoticeStatus;
