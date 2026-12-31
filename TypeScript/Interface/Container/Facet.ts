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
	Identity: "Identity",
	Facets: "Facets",
	Metadata: "Metadata",
	Lifecycle: "Lifecycle",
	Observation: "Observation",
	Security: "Security",
	Version: "Version",
	Presentation: "Presentation",
	TestEvidence: "TestEvidence",
	Delivery: "Delivery",
	Process: "Process",
	Composition: "Composition",
	Knowledge: "Knowledge",
	Buffer: "Buffer",
	Compatibility: "Compatibility",
	Performance: "Performance",
	Localization: "Localization",
	Environment: "Environment",
	Session: "Session",
	Audit: "Audit",
	Feature: "Feature",
	Conflict: "Conflict",
	Diagnostics: "Diagnostics",
	Extension: "Extension",
	IdentityAccess: "IdentityAccess",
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
	Identity: ["Identity", "ID", "Key", "Ref", "Alias", "Hash", "Version", "Tags"],
	Facets: ["Facets", "Facet", "Kind", "Subject", "Value"],
	Metadata: ["Metadata", "TypeSignature", "Shape", "Member", "Family"],
	Lifecycle: ["Lifecycle", "State", "Implementation", "Verification"],
	Observation: ["Observation", "Tests", "Probe", "Measurement"],
	Security: ["Security", "Guard", "OwnerGate", "Authority"],
	Version: ["Version", "Provenance", "Upstream", "Digest", "Certificate"],
	Presentation: ["Presentation", "Capability", "Tier", "Label", "Display"],
	TestEvidence: ["TestEvidence", "Tests", "Certificate", "Verification"],
	Delivery: ["Delivery", "SessionScope", "Direction", "ReplyPolicy", "Wire"],
	Process: ["Process", "Owner", "Host", "Platform", "Profile"],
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
};