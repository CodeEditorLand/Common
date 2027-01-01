/**
 * # Common/TypeScript/Interface/Container/Facet: one canonical facet model.
 *
 * @module Interface/Container/Facet
 *
 * ## Contract
 *
 * - Facet = Container<FacetKind>; canonical FacetRow carries ID, Facet
 *   (closed NoticeFacet enum), Subject, Name, Value, Source, Provenance, Weight.
 * - Facets is a typed collection keyed by the closed NoticeFacet enum (25
 *   facet catalog); no parallel FacetDescriptor or facet table exists.
 *
 * ## Limits
 *
 * - Type declarations only; CreateFacet lives in Function/Container.ts.
 */

import type { Container } from "./Container.js";
import type { Kind, NoFacets } from "./Kind.js";
import type { ContainerWeight } from "./Measurement.js";

/** Closed Notice facet catalog (25 facets). */
export type NoticeFacet =
	| "Identity"
	| "Facets"
	| "Metadata"
	| "Lifecycle"
	| "Observation"
	| "Security"
	| "Version"
	| "Presentation"
	| "TestEvidence"
	| "Delivery"
	| "Process"
	| "Composition"
	| "Knowledge"
	| "Buffer"
	| "Compatibility"
	| "Performance"
	| "Localization"
	| "Environment"
	| "Session"
	| "Audit"
	| "Feature"
	| "Conflict"
	| "Diagnostics"
	| "Extension"
	| "IdentityAccess";

/** Closed NoticeFacet labels in stable order. */
export const NoticeFacet: {
	readonly Identity: "Identity";

	readonly Facets: "Facets";

	readonly Metadata: "Metadata";

	readonly Lifecycle: "Lifecycle";

	readonly Observation: "Observation";

	readonly Security: "Security";

	readonly Version: "Version";

	readonly Presentation: "Presentation";

	readonly TestEvidence: "TestEvidence";

	readonly Delivery: "Delivery";

	readonly Process: "Process";

	readonly Composition: "Composition";

	readonly Knowledge: "Knowledge";

	readonly Buffer: "Buffer";

	readonly Compatibility: "Compatibility";

	readonly Performance: "Performance";

	readonly Localization: "Localization";

	readonly Environment: "Environment";

	readonly Session: "Session";

	readonly Audit: "Audit";

	readonly Feature: "Feature";

	readonly Conflict: "Conflict";

	readonly Diagnostics: "Diagnostics";

	readonly Extension: "Extension";

	readonly IdentityAccess: "IdentityAccess";

	readonly All: readonly NoticeFacet[];
} = {
	All: [
		"Identity",

		"Facets",

		"Metadata",

		"Lifecycle",

		"Observation",

		"Security",

		"Version",

		"Presentation",

		"TestEvidence",

		"Delivery",

		"Process",

		"Composition",

		"Knowledge",

		"Buffer",

		"Compatibility",

		"Performance",

		"Localization",

		"Environment",

		"Session",

		"Audit",

		"Feature",

		"Conflict",

		"Diagnostics",

		"Extension",

		"IdentityAccess",
	],

	Audit: "Audit",

	Buffer: "Buffer",

	Compatibility: "Compatibility",

	Composition: "Composition",

	Conflict: "Conflict",

	Delivery: "Delivery",

	Diagnostics: "Diagnostics",

	Environment: "Environment",

	Extension: "Extension",

	Facets: "Facets",

	Feature: "Feature",

	Identity: "Identity",

	IdentityAccess: "IdentityAccess",

	Knowledge: "Knowledge",

	Lifecycle: "Lifecycle",

	Localization: "Localization",

	Metadata: "Metadata",

	Observation: "Observation",

	Performance: "Performance",

	Presentation: "Presentation",

	Process: "Process",

	Security: "Security",

	Session: "Session",

	TestEvidence: "TestEvidence",

	Version: "Version",
};

/** One canonical typed facet row carried by Facet = Container<FacetKind>. */
export interface FacetRow {
	readonly ID: string;

	readonly Facet: NoticeFacet;

	readonly Subject: string;

	readonly Name: string;

	readonly Value: string;

	readonly Source: string;

	readonly Provenance: string;

	readonly Weight: ContainerWeight;
}

/** Kind of one canonical facet row. */
export interface FacetKind extends Kind {
	readonly Body: FacetRow;

	readonly Name: "Facet";

	readonly Facets: NoFacets;
}

/** Canonical Facet row alias. */
export type Facet = Container<FacetKind>;

/** Typed facet collection keyed by the closed NoticeFacet family. */
export interface Facets {
	readonly Rows: ReadonlyMap<NoticeFacet, Facet>;
}

/** Canonical field-name catalog per facet family (mirrors Rust NoticeFacet::Fields). */
export const NoticeFacetFieldNames: Readonly<
	Record<NoticeFacet, readonly string[]>
> = {
	Audit: [
		"Audit",

		"History",

		"Lineage",

		"Parent",

		"DerivedFrom",

		"Commit",

		"Timestamp",

		"Actor",

		"Action",

		"Result",

		"Evidence",

		"Signature",
	],

	Buffer: [
		"Buffer",

		"Backing",

		"Layout",

		"Policy",

		"Codec",

		"Version",

		"Measurement",

		"Cursor",

		"Capability",

		"Capacity",

		"Window",

		"Ring",

		"Slice",

		"Stream",

		"Shard",
	],

	Compatibility: [
		"Compatibility",

		"VersionRange",

		"Overlay",

		"Diff",

		"Migration",

		"Deprecation",

		"Rename",

		"Alias",

		"Fallback",

		"Decision",
	],

	Composition: [
		"Composition",

		"Members",

		"Schemas",

		"Shard",

		"Union",

		"Join",

		"Merge",

		"Product",

		"Sum",

		"Tuple",

		"Record",

		"HList",

		"Contains",

		"PartOf",

		"Graph",
	],

	Conflict: [
		"Conflict",

		"Resolution",

		"Collision",

		"Override",

		"Merge",

		"Precedence",

		"Winner",

		"Loser",

		"Refusal",

		"Fallback",
	],

	Delivery: ["Delivery", "SessionScope", "Direction", "ReplyPolicy", "Wire"],

	Diagnostics: [
		"Diagnostics",

		"ErrorTaxonomy",

		"DiagnosticCode",

		"MessageCatalog",

		"Refusal",

		"BoundaryError",

		"Limit",

		"Violation",

		"Warning",

		"Error",

		"Recovery",
	],

	Environment: [
		"Environment",

		"Platform",

		"Architecture",

		"Target",

		"Variant",

		"Profile",

		"Flavor",

		"Host",

		"OS",

		"Toolchain",

		"Configuration",

		"Secrets",
	],

	Extension: [
		"Extension",

		"ExtensionManifest",

		"ExtensionCompatibility",

		"Proposal",

		"Grant",

		"Trust",

		"Signature",

		"VSIX",

		"Engine",

		"Dependency",
	],

	Facets: ["Facets", "Facet", "Kind", "Subject", "Value"],

	Feature: [
		"Feature",

		"Capability",

		"Flag",

		"Tier",

		"Profile",

		"Variant",

		"Strategy",

		"Implementation",

		"Availability",

		"Gate",
	],

	Identity: [
		"Identity",

		"ID",

		"Key",

		"Ref",

		"Alias",

		"Hash",

		"Version",

		"Tags",
	],

	IdentityAccess: [
		"IdentityAccess",

		"Identity",

		"ID",

		"Key",

		"Ref",

		"Alias",

		"Hash",

		"Version",

		"Tags",

		"Principal",

		"Tenant",

		"Workspace",

		"Session",
	],

	Knowledge: [
		"Knowledge",

		"Schema",

		"Version",

		"Profile",

		"Shard",

		"Provenance",

		"Measurement",

		"Instances",

		"Coverage",

		"Index",

		"Catalog",

		"Buffer",

		"Graph",
	],

	Lifecycle: ["Lifecycle", "State", "Implementation", "Verification"],

	Localization: [
		"Localization",

		"Locale",

		"Language",

		"Timezone",

		"NLS",

		"MessageCatalog",

		"Translations",

		"Direction",
	],

	Metadata: ["Metadata", "TypeSignature", "Shape", "Member", "Family"],

	Observation: ["Observation", "Tests", "Probe", "Measurement"],

	Performance: [
		"Performance",

		"Latency",

		"Throughput",

		"Cost",

		"Budget",

		"Size",

		"Complexity",

		"Weight",

		"Risk",

		"SupportScore",

		"Coverage",

		"Capacity",

		"Memory",

		"CPU",

		"Concurrency",
	],

	Presentation: ["Presentation", "Capability", "Tier", "Label", "Display"],

	Process: ["Process", "Owner", "Host", "Platform", "Profile"],

	Security: ["Security", "Guard", "OwnerGate", "Authority"],

	Session: [
		"Session",

		"Scope",

		"Correlation",

		"Trace",

		"Causation",

		"Sequence",

		"Lease",

		"Generation",

		"Fence",

		"Cancellation",

		"Deadline",
	],

	TestEvidence: ["TestEvidence", "Tests", "Certificate", "Verification"],

	Version: ["Version", "Provenance", "Upstream", "Digest", "Certificate"],
};
