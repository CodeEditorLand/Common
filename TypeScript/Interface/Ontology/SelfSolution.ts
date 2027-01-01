/**
 * # Common/TypeScript/Interface/Ontology/SelfSolution: system as an exact solution of itself.
 *
 * @module Interface/Ontology/SelfSolution
 *
 * ## Contract
 *
 * - Mirrors Rust Carrier::Ontology::SelfSolution (Substrate/Carrier/Source/Ontology/SelfSolution.rs
 *   + SelfSolution/**): every concept is a Container row over the Container/Carrier/Ontology
 *   algebra, never a parallel root.
 * - Canonical names match the Rust owner: System, SystemDescriptor, Realization (with closed
 *   RealizationPlane and RealizationLanguage), Solve, Realize, VerifyFixedPoint, FixedPoint,
 *   Equivalence, Parity (+ ParityObligation), Conformance (+ ConformanceCheck and closed
 *   ConformanceCheckKind), Certificate (+ closed CertificateFamily), Evidence (+ closed
 *   EvidenceFamily), SolutionScope (canonical Scope row), SelfSolutionRegister, ExactnessReport.
 * - Projection reuses the canonical projection descriptor row (Projection = Container over
 *   ProjectionRow; mirrors ConnectorModel Projection) instead of a parallel type; Coverage and
 *   Fulfillment reuse the canonical ContainerMeasure payload (no parallel measurement row).
 * - Typed slots only: no Record<string, string> property bags, no inheritance tree.
 *
 * ## Limits
 *
 * - Type declarations and closed label constants only; runtime constructors live in
 *   @codeeditorland/common/Target/Function/Ontology.js.
 */

import type {
	Container,
	ContainerCount,
	ContainerMeasure,
	ContainerWeight,
	Kind,
	NoFacets,
	NoticeID,
	NoticeStatus,
	Placeholder,
	RelationMarker,
} from "../Container.js";
import type { TypeID } from "./Identity.js";
import type { TypeRegistry } from "./Registry.js";
import type { TypeRelationRow } from "./Relations.js";

/** Closed realization plane family (mirrors Rust RealizationPlane). */
export type RealizationPlane =
	| "LandRust"
	| "LandTypeScript"
	| "VSCodeRust"
	| "VSCodeNode"
	| "BuildSystem"
	| "ProductPlane";

/** Closed realization plane labels in stable order. */
export const RealizationPlane: {
	readonly LandRust: "LandRust";

	readonly LandTypeScript: "LandTypeScript";

	readonly VSCodeRust: "VSCodeRust";

	readonly VSCodeNode: "VSCodeNode";

	readonly BuildSystem: "BuildSystem";

	readonly ProductPlane: "ProductPlane";

	readonly All: readonly RealizationPlane[];
} = {
	All: [
		"LandRust",

		"LandTypeScript",

		"VSCodeRust",

		"VSCodeNode",

		"BuildSystem",

		"ProductPlane",
	],

	BuildSystem: "BuildSystem",

	LandRust: "LandRust",

	LandTypeScript: "LandTypeScript",

	ProductPlane: "ProductPlane",

	VSCodeNode: "VSCodeNode",

	VSCodeRust: "VSCodeRust",
};

/** Closed realization language family (mirrors Rust RealizationLanguage). */
export type RealizationLanguage = "Rust" | "TypeScript" | "Node" | "Mixed";

/** Closed realization language labels in stable order. */
export const RealizationLanguage: {
	readonly Rust: "Rust";

	readonly TypeScript: "TypeScript";

	readonly Node: "Node";

	readonly Mixed: "Mixed";

	readonly All: readonly RealizationLanguage[];
} = {
	All: ["Rust", "TypeScript", "Node", "Mixed"],

	Mixed: "Mixed",

	Node: "Node",

	Rust: "Rust",

	TypeScript: "TypeScript",
};

/** Closed certificate family (mirrors Rust CertificateFamily). */
export type CertificateFamily =
	| "FixedPoint"
	| "Equivalence"
	| "Parity"
	| "Conformance"
	| "Coverage"
	| "Fulfillment"
	| "Exactness";

/** Closed certificate family labels in stable order. */
export const CertificateFamily: {
	readonly FixedPoint: "FixedPoint";

	readonly Equivalence: "Equivalence";

	readonly Parity: "Parity";

	readonly Conformance: "Conformance";

	readonly Coverage: "Coverage";

	readonly Fulfillment: "Fulfillment";

	readonly Exactness: "Exactness";

	readonly All: readonly CertificateFamily[];
} = {
	All: [
		"FixedPoint",

		"Equivalence",

		"Parity",

		"Conformance",

		"Coverage",

		"Fulfillment",

		"Exactness",
	],

	Conformance: "Conformance",

	Coverage: "Coverage",

	Equivalence: "Equivalence",

	Exactness: "Exactness",

	FixedPoint: "FixedPoint",

	Fulfillment: "Fulfillment",

	Parity: "Parity",
};

/** Closed evidence family (mirrors Rust EvidenceFamily). */
export type EvidenceFamily =
	| "Source"
	| "Descriptor"
	| "Realization"
	| "Projection"
	| "Digest"
	| "Gate"
	| "Validator"
	| "Test"
	| "Relation"
	| "Coverage"
	| "Fulfillment"
	| "Placeholder";

/** Closed evidence family labels in stable order. */
export const EvidenceFamily: {
	readonly Source: "Source";

	readonly Descriptor: "Descriptor";

	readonly Realization: "Realization";

	readonly Projection: "Projection";

	readonly Digest: "Digest";

	readonly Gate: "Gate";

	readonly Validator: "Validator";

	readonly Test: "Test";

	readonly Relation: "Relation";

	readonly Coverage: "Coverage";

	readonly Fulfillment: "Fulfillment";

	readonly Placeholder: "Placeholder";

	readonly All: readonly EvidenceFamily[];
} = {
	All: [
		"Source",

		"Descriptor",

		"Realization",

		"Projection",

		"Digest",

		"Gate",

		"Validator",

		"Test",

		"Relation",

		"Coverage",

		"Fulfillment",

		"Placeholder",
	],

	Coverage: "Coverage",

	Descriptor: "Descriptor",

	Digest: "Digest",

	Fulfillment: "Fulfillment",

	Gate: "Gate",

	Placeholder: "Placeholder",

	Projection: "Projection",

	Realization: "Realization",

	Relation: "Relation",

	Source: "Source",

	Test: "Test",

	Validator: "Validator",
};

/** Closed conformance check kind (mirrors Rust ConformanceCheckKind). */
export type ConformanceCheckKind =
	| "DescriptorPresent"
	| "RealizationPresent"
	| "StatusResolved"
	| "ProjectionResolved"
	| "ProjectionDigest"
	| "CanonicalPresent"
	| "ScopeStratified";

/** Closed conformance check kind labels in stable order. */
export const ConformanceCheckKind: {
	readonly DescriptorPresent: "DescriptorPresent";

	readonly RealizationPresent: "RealizationPresent";

	readonly StatusResolved: "StatusResolved";

	readonly ProjectionResolved: "ProjectionResolved";

	readonly ProjectionDigest: "ProjectionDigest";

	readonly CanonicalPresent: "CanonicalPresent";

	readonly ScopeStratified: "ScopeStratified";

	readonly All: readonly ConformanceCheckKind[];
} = {
	All: [
		"DescriptorPresent",

		"RealizationPresent",

		"StatusResolved",

		"ProjectionResolved",

		"ProjectionDigest",

		"CanonicalPresent",

		"ScopeStratified",
	],

	CanonicalPresent: "CanonicalPresent",

	DescriptorPresent: "DescriptorPresent",

	ProjectionDigest: "ProjectionDigest",

	ProjectionResolved: "ProjectionResolved",

	RealizationPresent: "RealizationPresent",

	ScopeStratified: "ScopeStratified",

	StatusResolved: "StatusResolved",
};

/** Closed projection kind (mirrors Rust ConnectorModel ProjectionKind). */
export type ProjectionKind =
	| "Rust"
	| "TypeScript"
	| "Node"
	| "DTO"
	| "Dispatch"
	| "Graph"
	| "Gate"
	| "Catalog"
	| "Documentation"
	| "BuildArtifact"
	| "VM"
	| "Test"
	| "Configuration";

/** Closed projection kind labels in stable order. */
export const ProjectionKind: {
	readonly Rust: "Rust";

	readonly TypeScript: "TypeScript";

	readonly Node: "Node";

	readonly DTO: "DTO";

	readonly Dispatch: "Dispatch";

	readonly Graph: "Graph";

	readonly Gate: "Gate";

	readonly Catalog: "Catalog";

	readonly Documentation: "Documentation";

	readonly BuildArtifact: "BuildArtifact";

	readonly VM: "VM";

	readonly Test: "Test";

	readonly Configuration: "Configuration";

	readonly All: readonly ProjectionKind[];
} = {
	All: [
		"Rust",

		"TypeScript",

		"Node",

		"DTO",

		"Dispatch",

		"Graph",

		"Gate",

		"Catalog",

		"Documentation",

		"BuildArtifact",

		"VM",

		"Test",

		"Configuration",
	],

	BuildArtifact: "BuildArtifact",

	Catalog: "Catalog",

	Configuration: "Configuration",

	DTO: "DTO",

	Dispatch: "Dispatch",

	Documentation: "Documentation",

	Gate: "Gate",

	Graph: "Graph",

	Node: "Node",

	Rust: "Rust",

	Test: "Test",

	TypeScript: "TypeScript",

	VM: "VM",
};

/** Typed projection descriptor row (mirrors Rust ConnectorModel ProjectionFields). */
export interface ProjectionRow {
	readonly Kind: ProjectionKind;

	readonly Source: string;

	readonly Target: string;

	readonly Generator: string;

	readonly Realization: string;

	readonly Idempotent: boolean;

	readonly Digest: string;
}

/** Kind of the canonical projection descriptor Container row. */
export interface ProjectionKindSchema extends Kind {
	readonly Body: ProjectionRow;

	readonly Name: "Projection";

	readonly Facets: NoFacets;
}

/** Canonical projection descriptor: Projection = Container<ProjectionKindSchema>. */
export type Projection = Container<ProjectionKindSchema>;

/** Canonical Coverage row alias: reuses the ContainerMeasure payload (no parallel measurement row). */
export type ContainerCoverage = ContainerMeasure;

/** Canonical Fulfillment row alias: reuses the ContainerMeasure payload (no parallel measurement row). */
export type ContainerFulfillment = ContainerMeasure;

/** Canonical Progress row alias: reuses the ContainerMeasure payload. */
export type ContainerProgress = ContainerMeasure;

/** Canonical Impact row alias: reuses the ContainerMeasure payload. */
export type ContainerImpact = ContainerMeasure;

/** One required Container row of an exactness scope. */
export interface RequiredContainer {
	readonly ContainerID: NoticeID;

	readonly Name: string;

	readonly Kind: string;

	readonly Owner: string;

	readonly Plane: string;

	readonly Status: NoticeStatus;

	readonly Required: boolean;
}

/** Typed body row of one exactness Scope Container (SolutionScope). */
export interface SolutionScopeRow {
	readonly ScopeID: NoticeID;

	readonly Name: string;

	readonly MetaLevel: number;

	readonly ObjectLevel: number;

	readonly AllowUnresolved: number;

	readonly Required: readonly RequiredContainer[];
}

/** Kind of the canonical SolutionScope Container row. */
export interface ScopeKind extends Kind {
	readonly Body: SolutionScopeRow;

	readonly Name: "Scope";

	readonly Facets: NoFacets;
}

/** Canonical exactness scope row: SolutionScope = Container<ScopeKind>. */
export type SolutionScope = Container<ScopeKind>;

/** Typed body row of one System root Container. */
export interface SystemRow {
	readonly SystemID: NoticeID;

	readonly Name: string;

	readonly MetaLevel: number;

	readonly ObjectLevel: number;

	readonly DescriptorID: NoticeID;

	readonly ScopeID: NoticeID;

	readonly Realizations: readonly NoticeID[];

	readonly Projections: readonly NoticeID[];

	readonly FixedPointID: NoticeID;

	readonly CertificateIDs: readonly NoticeID[];

	readonly ResidualGaps: readonly NoticeID[];
}

/** Kind of the canonical System root Container row. */
export interface SystemKind extends Kind {
	readonly Body: SystemRow;

	readonly Name: "System";

	readonly Facets: NoFacets;
}

/** Canonical system root row: System = Container<SystemKind>. */
export type System = Container<SystemKind>;

/** Typed body row of one SystemDescriptor Container. */
export interface SystemDescriptorRow {
	readonly DescriptorID: NoticeID;

	readonly Name: string;

	readonly MetaLevel: number;

	readonly ObjectLevel: number;

	readonly ScopeID: NoticeID;

	readonly Registry: TypeRegistry;

	readonly Relations: readonly TypeRelationRow[];

	readonly RealizationIDs: readonly NoticeID[];

	readonly ProjectionIDs: readonly NoticeID[];

	readonly Digest: string;
}

/** Kind of the canonical SystemDescriptor Container row. */
export interface SystemDescriptorKind extends Kind {
	readonly Body: SystemDescriptorRow;

	readonly Name: "SystemDescriptor";

	readonly Facets: NoFacets;
}

/** Canonical system descriptor row: SystemDescriptor = Container<SystemDescriptorKind>. */
export type SystemDescriptor = Container<SystemDescriptorKind>;

/** Typed body row of one Realization Container. */
export interface RealizationRow {
	readonly RealizationID: NoticeID;

	readonly Name: string;

	readonly Plane: RealizationPlane;

	readonly Language: RealizationLanguage;

	readonly Owner: string;

	readonly Root: string;

	readonly DescriptorID: NoticeID;

	readonly Status: NoticeStatus;

	readonly Canonical: readonly NoticeID[];

	readonly ProjectionIDs: readonly NoticeID[];

	readonly Digest: string;
}

/** Kind of the canonical Realization Container row. */
export interface RealizationKind extends Kind {
	readonly Body: RealizationRow;

	readonly Name: "Realization";

	readonly Facets: NoFacets;
}

/** Canonical realization row: Realization = Container<RealizationKind>. */
export type Realization = Container<RealizationKind>;

/** Typed body row of one Solve Container. */
export interface SolveRow {
	readonly SolveID: NoticeID;

	readonly DescriptorID: NoticeID;

	readonly ScopeID: NoticeID;

	readonly Required: ContainerCount;

	readonly ProjectionIDs: readonly NoticeID[];

	readonly Status: NoticeStatus;

	readonly Digest: string;
}

/** Kind of the canonical Solve Container row. */
export interface SolveKind extends Kind {
	readonly Body: SolveRow;

	readonly Name: "Solve";

	readonly Facets: NoFacets;
}

/** Canonical solve row: Solve = Container<SolveKind>. */
export type Solve = Container<SolveKind>;

/** Typed body row of one Realize Container. */
export interface RealizeRow {
	readonly RealizeID: NoticeID;

	readonly ProjectionID: NoticeID;

	readonly RealizationID: NoticeID;

	readonly Target: string;

	readonly Digest: string;

	readonly Idempotent: boolean;

	readonly Status: NoticeStatus;
}

/** Kind of the canonical Realize Container row. */
export interface RealizeKind extends Kind {
	readonly Body: RealizeRow;

	readonly Name: "Realize";

	readonly Facets: NoFacets;
}

/** Canonical realize row: Realize = Container<RealizeKind>. */
export type Realize = Container<RealizeKind>;

/** Typed body row of one VerifyFixedPoint Container. */
export interface VerifyFixedPointRow {
	readonly VerifyID: NoticeID;

	readonly SystemID: NoticeID;

	readonly DescriptorID: NoticeID;

	readonly DescriptorDigest: string;

	readonly RealizedDigest: string;

	readonly Equivalent: boolean;

	readonly Holds: boolean;

	readonly FixedPointID: NoticeID;

	readonly CertificateID: NoticeID;

	readonly Status: NoticeStatus;
}

/** Kind of the canonical VerifyFixedPoint Container row. */
export interface VerifyFixedPointKind extends Kind {
	readonly Body: VerifyFixedPointRow;

	readonly Name: "VerifyFixedPoint";

	readonly Facets: NoFacets;
}

/** Canonical fixed-point verification row: VerifyFixedPoint = Container<VerifyFixedPointKind>. */
export type VerifyFixedPoint = Container<VerifyFixedPointKind>;

/** Typed body row of one FixedPoint Container. */
export interface FixedPointRow {
	readonly FixedPointID: NoticeID;

	readonly SystemID: NoticeID;

	readonly DescriptorID: NoticeID;

	readonly DescriptorDigest: string;

	readonly RealizedDigest: string;

	readonly Equivalent: boolean;

	readonly Stable: boolean;

	readonly Iterations: number;

	readonly EquivalenceID: NoticeID;

	readonly CertificateID: NoticeID;

	readonly ResidualGaps: ContainerCount;

	readonly Status: NoticeStatus;
}

/** Kind of the canonical FixedPoint Container row. */
export interface FixedPointKind extends Kind {
	readonly Body: FixedPointRow;

	readonly Name: "FixedPoint";

	readonly Facets: NoFacets;
}

/** Canonical fixed point row: FixedPoint = Container<FixedPointKind>. */
export type FixedPoint = Container<FixedPointKind>;

/** Typed body row of one Equivalence Container. */
export interface EquivalenceRow {
	readonly EquivalenceID: NoticeID;

	readonly Left: NoticeID;

	readonly Right: NoticeID;

	readonly Relation: RelationMarker;

	readonly Holds: boolean;

	readonly Witness: string;

	readonly ScopeID: NoticeID;

	readonly CertificateID: NoticeID;
}

/** Kind of the canonical Equivalence Container row. */
export interface EquivalenceKind extends Kind {
	readonly Body: EquivalenceRow;

	readonly Name: "Equivalence";

	readonly Facets: NoFacets;
}

/** Canonical equivalence row: Equivalence = Container<EquivalenceKind>. */
export type Equivalence = Container<EquivalenceKind>;

/** One typed parity obligation between two realizations over one canonical notice identity. */
export interface ParityObligation {
	readonly ObligationID: NoticeID;

	readonly Canonical: NoticeID;

	readonly Left: NoticeID;

	readonly Right: NoticeID;

	readonly Relation: RelationMarker;

	readonly Required: boolean;

	readonly Holds: boolean;

	readonly Witness: string;
}

/** Typed body row of one Parity Container. */
export interface ParityRow {
	readonly ParityID: NoticeID;

	readonly LeftRealization: NoticeID;

	readonly RightRealization: NoticeID;

	readonly ScopeID: NoticeID;

	readonly Obligations: readonly ParityObligation[];

	readonly Passed: ContainerCount;

	readonly Total: ContainerCount;

	readonly Holds: boolean;

	readonly CertificateID: NoticeID;
}

/** Kind of the canonical Parity Container row. */
export interface ParityKind extends Kind {
	readonly Body: ParityRow;

	readonly Name: "Parity";

	readonly Facets: NoFacets;
}

/** Canonical parity row: Parity = Container<ParityKind>. */
export type Parity = Container<ParityKind>;

/** One typed conformance check row. */
export interface ConformanceCheck {
	readonly CheckID: NoticeID;

	readonly Kind: ConformanceCheckKind;

	readonly Required: boolean;

	readonly Holds: boolean;

	readonly Witness: string;
}

/** Typed body row of one Conformance Container. */
export interface ConformanceRow {
	readonly ConformanceID: NoticeID;

	readonly RealizationID: NoticeID;

	readonly DescriptorID: NoticeID;

	readonly ScopeID: NoticeID;

	readonly Checks: readonly ConformanceCheck[];

	readonly Passed: ContainerCount;

	readonly Total: ContainerCount;

	readonly Holds: boolean;

	readonly CertificateID: NoticeID;
}

/** Kind of the canonical Conformance Container row. */
export interface ConformanceKind extends Kind {
	readonly Body: ConformanceRow;

	readonly Name: "Conformance";

	readonly Facets: NoFacets;
}

/** Canonical conformance row: Conformance = Container<ConformanceKind>. */
export type Conformance = Container<ConformanceKind>;

/** Typed body row of one Certificate Container. */
export interface CertificateRow {
	readonly CertificateID: NoticeID;

	readonly Kind: CertificateFamily;

	readonly Subject: NoticeID;

	readonly ScopeID: NoticeID;

	readonly Digest: string;

	readonly Holds: boolean;

	readonly Issuer: string;

	readonly Evidence: readonly NoticeID[];

	readonly Provenance: string;
}

/** Kind of the canonical Certificate Container row. */
export interface CertificateKind extends Kind {
	readonly Body: CertificateRow;

	readonly Name: "Certificate";

	readonly Facets: NoFacets;
}

/** Canonical certificate row: Certificate = Container<CertificateKind>. */
export type Certificate = Container<CertificateKind>;

/** Typed body row of one Evidence Container. */
export interface EvidenceRow {
	readonly EvidenceID: NoticeID;

	readonly Family: EvidenceFamily;

	readonly Subject: NoticeID;

	readonly Reference: string;

	readonly Digest: string;

	readonly Weight: ContainerWeight;

	readonly Valid: boolean;
}

/** Kind of the canonical Evidence Container row. */
export interface EvidenceKind extends Kind {
	readonly Body: EvidenceRow;

	readonly Name: "Evidence";

	readonly Facets: NoFacets;
}

/** Canonical evidence row: Evidence = Container<EvidenceKind>. */
export type Evidence = Container<EvidenceKind>;

/** Typed body row of one SelfSolutionRegister Container. */
export interface SelfSolutionRegisterRow {
	readonly RegisterID: NoticeID;

	readonly SystemID: NoticeID;

	readonly DescriptorID: NoticeID;

	readonly ScopeID: NoticeID;

	readonly Systems: ReadonlyMap<NoticeID, System>;

	readonly Descriptors: ReadonlyMap<NoticeID, SystemDescriptor>;

	readonly Realizations: ReadonlyMap<NoticeID, Realization>;

	readonly Projections: ReadonlyMap<NoticeID, Projection>;

	readonly Solves: ReadonlyMap<NoticeID, Solve>;

	readonly Realizes: ReadonlyMap<NoticeID, Realize>;

	readonly FixedPoints: ReadonlyMap<NoticeID, FixedPoint>;

	readonly VerifyFixedPoints: ReadonlyMap<NoticeID, VerifyFixedPoint>;

	readonly Equivalences: ReadonlyMap<NoticeID, Equivalence>;

	readonly Parities: ReadonlyMap<NoticeID, Parity>;

	readonly Conformances: ReadonlyMap<NoticeID, Conformance>;

	readonly Certificates: ReadonlyMap<NoticeID, Certificate>;

	readonly Evidences: ReadonlyMap<NoticeID, Evidence>;

	readonly Scopes: ReadonlyMap<NoticeID, SolutionScope>;

	readonly ResidualGaps: readonly Placeholder[];
}

/** Kind of the canonical SelfSolutionRegister Container row. */
export interface SelfSolutionRegisterKind extends Kind {
	readonly Body: SelfSolutionRegisterRow;

	readonly Name: "SelfSolutionRegister";

	readonly Facets: NoFacets;
}

/** Canonical self-solution register view: SelfSolutionRegister = Container<SelfSolutionRegisterKind>. */
export type SelfSolutionRegister = Container<SelfSolutionRegisterKind>;

/** Typed body row of one ExactnessReport Container. */
export interface ExactnessReportRow {
	readonly ReportID: NoticeID;

	readonly SystemID: NoticeID;

	readonly ScopeID: NoticeID;

	readonly Required: ContainerCount;

	readonly Covered: ContainerCount;

	readonly Fulfilled: ContainerCount;

	readonly Missing: ContainerCount;

	readonly Stub: ContainerCount;

	readonly FallbackOnly: ContainerCount;

	readonly ResidualGaps: ContainerCount;

	readonly Coverage?: ContainerCoverage;

	readonly Fulfillment?: ContainerFulfillment;

	readonly Progress?: ContainerProgress;

	readonly Impact?: ContainerImpact;

	readonly FixedPointHolds: boolean;

	readonly ParityHolds: boolean;

	readonly ConformanceHolds: boolean;

	readonly CertificateHolds: boolean;

	readonly Exact: boolean;
}

/** Kind of the canonical ExactnessReport Container row. */
export interface ExactnessReportKind extends Kind {
	readonly Body: ExactnessReportRow;

	readonly Name: "ExactnessReport";

	readonly Facets: NoFacets;
}

/** Canonical exactness report row: ExactnessReport = Container<ExactnessReportKind>. */
export type ExactnessReport = Container<ExactnessReportKind>;
