/**
 * # Common/TypeScript/Interface/Container/Kind: the Kind schema and typed slot rows.
 *
 * @module Interface/Container/Kind
 *
 * ## Contract
 *
 * - Kind is the schema of a subject and binds typed slots: Body, Status,
 *   Authority, Rule, Origin, Measure, Context, Channel, Link, Ability, View,
 *   Store, Layout, Wire, Shape, Facets (+ Name).
 * - Closed domain enums: NoticeStatus, NoticeFacet (Facet.ts), ChannelKind
 *   (Channel.ts), RelationMarker, PlaceholderState (Placeholder.ts),
 *   ContainerDimension (Measurement.ts).
 * - Every slot row is typed; no stringly bag and no parallel slot table.
 *
 * ## Limits
 *
 * - Type declarations only; runtime constructors live in Function/Container.ts.
 */

import type { Channel } from "./Channel.js";
import type {
	ContainerCount,
	ContainerMeasure,
	ContainerWeight,
} from "./Measurement.js";

/** Status of one Container/Notice row in lifecycle order. */
export type NoticeStatus =
	| "Declared"
	| "Described"
	| "Owned"
	| "Implemented"
	| "Reachable"
	| "Verified"
	| "Disabled"
	| "Missing"
	| "Stub"
	| "FallbackOnly";

/** Closed NoticeStatus labels and lifecycle order. */
export const NoticeStatus: {
	readonly Declared: "Declared";

	readonly Described: "Described";

	readonly Owned: "Owned";

	readonly Implemented: "Implemented";

	readonly Reachable: "Reachable";

	readonly Verified: "Verified";

	readonly Disabled: "Disabled";

	readonly Missing: "Missing";

	readonly Stub: "Stub";

	readonly FallbackOnly: "FallbackOnly";

	readonly All: readonly NoticeStatus[];
} = {
	All: [
		"Declared",

		"Described",

		"Owned",

		"Implemented",

		"Reachable",

		"Verified",

		"Disabled",

		"Missing",

		"Stub",

		"FallbackOnly",
	],

	Declared: "Declared",

	Described: "Described",

	Disabled: "Disabled",

	FallbackOnly: "FallbackOnly",

	Implemented: "Implemented",

	Missing: "Missing",

	Owned: "Owned",

	Reachable: "Reachable",

	Stub: "Stub",

	Verified: "Verified",
};

/** Portable lifecycle score (0..=100); Disabled/Missing score 0, Stub 25, FallbackOnly 60. */
export const NoticeStatusScore: Readonly<Record<NoticeStatus, number>> = {
	Declared: 10,

	Described: 20,

	Disabled: 0,

	FallbackOnly: 60,

	Implemented: 55,

	Missing: 0,

	Owned: 35,

	Reachable: 75,

	Stub: 25,

	Verified: 100,
};

/** Stable Container/Notice identity (NoticeID = EntityID). */
export type NoticeID = string;

/** Stable Entity identity alias of NoticeID. */
export type EntityID = NoticeID;

/** Stable Notice key. */
export type NoticeKey = string;

/** Notice kind label. */
export type NoticeKind = string;

/** Notice pattern label. */
export type NoticePattern = string;

/** Notice state label. */
export type NoticeState = string;

/** Notice authority label. */
export type NoticeAuthority = string;

/** Closed relation marker family: core algebra markers plus Canonical Type Ontology markers. */
export type RelationMarker =
	| "Owns"
	| "Derives"
	| "Encodes"
	| "Routes"
	| "Guards"
	| "Verifies"
	| "Projects"
	| "Implements"
	| "Contains"
	| "Migrates"
	| "Profiles"
	| "Versions"
	| "Measures"
	| "Hosts"
	| "Runs"
	| "Supports"
	| "PartOf"
	| "Provides"
	| "Requires"
	| "MapsTo"
	| "Generates"
	| "Checks"
	| "Resolves"
	| "RefersTo"
	| "Issues"
	| "Describes"
	| "StoredIn"
	| "Notifies"
	| "IsA"
	| "InstanceOf"
	| "DerivedFrom"
	| "EmanatesFrom"
	| "TransformsInto"
	| "DependsOn"
	| "EquivalentTo"
	| "Opposes"
	| "References";

/** Closed RelationMarker labels in stable order. */
export const RelationMarker: {
	readonly Owns: "Owns";

	readonly Derives: "Derives";

	readonly Encodes: "Encodes";

	readonly Routes: "Routes";

	readonly Guards: "Guards";

	readonly Verifies: "Verifies";

	readonly Projects: "Projects";

	readonly Implements: "Implements";

	readonly Contains: "Contains";

	readonly Migrates: "Migrates";

	readonly Profiles: "Profiles";

	readonly Versions: "Versions";

	readonly Measures: "Measures";

	readonly Hosts: "Hosts";

	readonly Runs: "Runs";

	readonly Supports: "Supports";

	readonly PartOf: "PartOf";

	readonly Provides: "Provides";

	readonly Requires: "Requires";

	readonly MapsTo: "MapsTo";

	readonly Generates: "Generates";

	readonly Checks: "Checks";

	readonly Resolves: "Resolves";

	readonly RefersTo: "RefersTo";

	readonly Issues: "Issues";

	readonly Describes: "Describes";

	readonly StoredIn: "StoredIn";

	readonly Notifies: "Notifies";

	readonly IsA: "IsA";

	readonly InstanceOf: "InstanceOf";

	readonly DerivedFrom: "DerivedFrom";

	readonly EmanatesFrom: "EmanatesFrom";

	readonly TransformsInto: "TransformsInto";

	readonly DependsOn: "DependsOn";

	readonly EquivalentTo: "EquivalentTo";

	readonly Opposes: "Opposes";

	readonly References: "References";

	readonly All: readonly RelationMarker[];
} = {
	All: [
		"Owns",

		"Derives",

		"Encodes",

		"Routes",

		"Guards",

		"Verifies",

		"Projects",

		"Implements",

		"Contains",

		"Migrates",

		"Profiles",

		"Versions",

		"Measures",

		"Hosts",

		"Runs",

		"Supports",

		"PartOf",

		"Provides",

		"Requires",

		"MapsTo",

		"Generates",

		"Checks",

		"Resolves",

		"RefersTo",

		"Issues",

		"Describes",

		"StoredIn",

		"Notifies",

		"IsA",

		"InstanceOf",

		"DerivedFrom",

		"EmanatesFrom",

		"TransformsInto",

		"DependsOn",

		"EquivalentTo",

		"Opposes",

		"References",
	],

	Checks: "Checks",

	Contains: "Contains",

	DependsOn: "DependsOn",

	DerivedFrom: "DerivedFrom",

	Derives: "Derives",

	Describes: "Describes",

	EmanatesFrom: "EmanatesFrom",

	Encodes: "Encodes",

	EquivalentTo: "EquivalentTo",

	Generates: "Generates",

	Guards: "Guards",

	Hosts: "Hosts",

	Implements: "Implements",

	InstanceOf: "InstanceOf",

	IsA: "IsA",

	Issues: "Issues",

	MapsTo: "MapsTo",

	Measures: "Measures",

	Migrates: "Migrates",

	Notifies: "Notifies",

	Opposes: "Opposes",

	Owns: "Owns",

	PartOf: "PartOf",

	Profiles: "Profiles",

	Projects: "Projects",

	Provides: "Provides",

	References: "References",

	RefersTo: "RefersTo",

	Requires: "Requires",

	Resolves: "Resolves",

	Routes: "Routes",

	Runs: "Runs",

	StoredIn: "StoredIn",

	Supports: "Supports",

	TransformsInto: "TransformsInto",

	Verifies: "Verifies",

	Versions: "Versions",
};

/** Typed Rule slot row. */
export interface RuleFields {
	readonly Policy: string;

	readonly Guard: string;

	readonly Effect: string;

	readonly Reply: string;

	readonly Tier: string;

	readonly Capability: string;
}

/** Typed Origin/provenance slot row. */
export interface OriginFields {
	readonly Generator: string;

	readonly UpstreamVersion: string;

	readonly UpstreamDigest: string;

	readonly Certificate: string;

	readonly Source: string;
}

/** Typed Context slot row. */
export interface ContextFields {
	readonly Session: string;

	readonly Window: string;

	readonly Profile: string;

	readonly Variant: string;

	readonly Scope: string;
}

/** Typed Link slot row: relations are Containers with status/provenance/facets/channel. */
export interface LinkFields {
	readonly Source: string;

	readonly Target: string;

	readonly Relation: RelationMarker;

	readonly Label: string;

	readonly PartOf: string;

	readonly Contains: string;

	readonly Role: string;

	readonly Cardinality: string;

	readonly Order: number;

	readonly Weight: ContainerWeight;
}

/** Typed Ability/capability slot row. */
export interface AbilityFields {
	readonly Capability: string;

	readonly Tier: string;

	readonly Gate: string;

	readonly Authority: string;
}

/** Typed View slot row. */
export interface ViewFields {
	readonly Kind: string;

	readonly Selector: string;

	readonly Projection: string;

	readonly Owner: string;
}

/** Typed Store slot row. */
export interface StoreFields {
	readonly Owner: string;

	readonly Kind: string;

	readonly Key: string;

	readonly Shard: string;

	readonly Version: string;
}

/** Typed Layout slot row. */
export interface LayoutFields {
	readonly Kind: string;

	readonly Backing: string;

	readonly Cursor: string;

	readonly Shard: string;
}

/** Typed Wire/codec slot row. */
export interface WireFields {
	readonly Codec: string;

	readonly Transport: string;

	readonly Direction: string;

	readonly Framing: string;
}

/** Typed Shape slot row. */
export interface ShapeFields {
	readonly Name: string;

	readonly Kind: string;

	readonly Signature: string;

	readonly Pattern: string;
}

/** No facets default: kinds that carry no facet rows use an empty tuple. */
export type NoFacets = readonly [];

/** The one Kind interface carrying every associated slot type of Container. */
export interface Kind {
	readonly Body: unknown;

	readonly Status: NoticeStatus;

	readonly Authority: string;

	readonly Rule: RuleFields;

	readonly Origin: OriginFields;

	readonly Measure: ContainerMeasure;

	readonly Context: ContextFields;

	readonly Link: LinkFields;

	readonly Ability: AbilityFields;

	readonly View: ViewFields;

	readonly Store: StoreFields;

	readonly Layout: LayoutFields;

	readonly Wire: WireFields;

	readonly Shape: ShapeFields;

	readonly Channel: Channel;

	readonly Facets: NoFacets;

	readonly Name: string;
}

/** Any Kind whose Body is a typed row; helper for generic constructors. */
export type KindOf<Body, Name extends string = string> = Kind & {
	readonly Body: Body;

	readonly Name: Name;
};
