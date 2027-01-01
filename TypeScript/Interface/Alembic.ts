/**
 * # Common/TypeScript/Interface/Alembic: alembic flows, the Alembic Register and the travel/genetic-distance benchmark.
 *
 * @module Interface/Alembic
 *
 * ## Contract
 *
 * - Mirrors Rust Carrier::AlembicModel (Substrate/Carrier/Source/AlembicModel.rs): every concept is a
 *   Container row over the Container/Carrier/Ontology algebra, never a parallel root.
 * - AlembicFlow = Container<AlembicFlowKind>; AlembicRegister = Container<AlembicRegisterKind>;
 *   AlembicBenchmarkReport = Container<AlembicBenchmarkReportKind>; AlembicTransformation is the
 *   closed transformation family; AlembicBenchmark is the typed ContainerMeasure-backed value.
 * - Typed slots only: no Record<string, string> property bags; reuse links are canonical
 *   TypeRelationRow rows from the Ontology owner.
 *
 * ## Limits
 *
 * - Type declarations and closed label constants only; runtime constructors live in
 *   @codeeditorland/common/Target/Function/Alembic.js.
 */

import type {
	Container,
	ContainerCount,
	ContainerMeasure,
	ContainerRatio,
	Kind,
	NoFacets,
	NoticeID,
	NoticeStatus,
} from "./Container.js";
import type { TypeRelationRow } from "./Ontology.js";

/** Closed alembic transformation family (mirrors Rust AlembicTransformation). */
export type AlembicTransformation =
	| "ReModel"
	| "Translate"
	| "Generalize"
	| "Consolidate"
	| "Deduplicate"
	| "Condense"
	| "Reuse"
	| "Generate"
	| "DeleteSuperseded"
	| "Project"
	| "Normalize"
	| "Split"
	| "Merge"
	| "Rename";

/** Closed alembic transformation labels in stable order. */
export const AlembicTransformation: {
	readonly ReModel: "ReModel";

	readonly Translate: "Translate";

	readonly Generalize: "Generalize";

	readonly Consolidate: "Consolidate";

	readonly Deduplicate: "Deduplicate";

	readonly Condense: "Condense";

	readonly Reuse: "Reuse";

	readonly Generate: "Generate";

	readonly DeleteSuperseded: "DeleteSuperseded";

	readonly Project: "Project";

	readonly Normalize: "Normalize";

	readonly Split: "Split";

	readonly Merge: "Merge";

	readonly Rename: "Rename";

	readonly All: readonly AlembicTransformation[];
} = {
	All: [
		"ReModel",

		"Translate",

		"Generalize",

		"Consolidate",

		"Deduplicate",

		"Condense",

		"Reuse",

		"Generate",

		"DeleteSuperseded",

		"Project",

		"Normalize",

		"Split",

		"Merge",

		"Rename",
	],

	Condense: "Condense",

	Consolidate: "Consolidate",

	Deduplicate: "Deduplicate",

	DeleteSuperseded: "DeleteSuperseded",

	Generalize: "Generalize",

	Generate: "Generate",

	Merge: "Merge",

	Normalize: "Normalize",

	Project: "Project",

	ReModel: "ReModel",

	Rename: "Rename",

	Reuse: "Reuse",

	Split: "Split",

	Translate: "Translate",
};

/** Alembic flow body row: touched artifacts, canonical restatement, generalized reusable type/framework, typed reuse links, preservation witness, travel and genetic-distance ratios, consolidations, deletions, owner, follow-ups and lifecycle state. */
export interface AlembicFlowRow {
	readonly FlowID: string;

	readonly Name: string;

	readonly Transformation: AlembicTransformation;

	readonly Touched: readonly string[];

	readonly Source: string;

	readonly Target: string;

	readonly CanonicalRestatement: string;

	readonly Generalized: string;

	readonly ReuseLinks: readonly TypeRelationRow[];

	readonly Witness: string;

	readonly Preserved: boolean;

	readonly Travel: ContainerRatio;

	readonly GeneticDistance: ContainerRatio;

	readonly Consolidations: readonly string[];

	readonly Deletions: readonly string[];

	readonly Owner: string;

	readonly FollowUps: readonly string[];

	readonly State: NoticeStatus;
}

/** Alembic flow Kind schema (mirrors Rust AlembicFlowSubject). */
export interface AlembicFlowKind extends Kind {
	readonly Body: AlembicFlowRow;

	readonly Status: NoticeStatus;

	readonly Name: "AlembicFlow";

	readonly Facets: NoFacets;
}

/** Canonical alembic flow row: AlembicFlow = Container<AlembicFlowKind>. */
export type AlembicFlow = Container<AlembicFlowKind>;

/** Alembic register body row: flows keyed by FlowID in one ordered map (one owner). */
export interface AlembicRegisterRow {
	readonly RegisterID: string;

	readonly Name: string;

	readonly Flows: ReadonlyMap<NoticeID, AlembicFlow>;
}

/** Alembic register Kind schema (mirrors Rust AlembicRegisterKind). */
export interface AlembicRegisterKind extends Kind {
	readonly Body: AlembicRegisterRow;

	readonly Status: NoticeStatus;

	readonly Name: "AlembicRegister";

	readonly Facets: NoFacets;
}

/** Canonical alembic register view: AlembicRegister = Container<AlembicRegisterKind>. */
export type AlembicRegister = Container<AlembicRegisterKind>;

/** Typed travel/genetic-distance benchmark value in Container measurement units (1 flow = 1 C). */
export interface AlembicBenchmark {
	readonly Flows: ContainerCount;

	readonly Travel: ContainerRatio;

	readonly GeneticDistance: ContainerRatio;

	readonly Reuse: ContainerRatio;

	readonly Consolidations: ContainerCount;

	readonly Deletions: ContainerCount;

	readonly Measure: ContainerMeasure;

	readonly Complete: boolean;
}

/** Alembic benchmark report body row. */
export interface AlembicBenchmarkReportRow {
	readonly ReportID: string;

	readonly Owner: string;

	readonly Benchmark: AlembicBenchmark;

	readonly Evidence: string;

	readonly State: NoticeStatus;
}

/** Alembic benchmark report Kind schema (mirrors Rust AlembicBenchmarkReportKind). */
export interface AlembicBenchmarkReportKind extends Kind {
	readonly Body: AlembicBenchmarkReportRow;

	readonly Status: NoticeStatus;

	readonly Name: "AlembicBenchmarkReport";

	readonly Facets: NoFacets;
}

/** Canonical benchmark report row: AlembicBenchmarkReport = Container<AlembicBenchmarkReportKind>. */
export type AlembicBenchmarkReport = Container<AlembicBenchmarkReportKind>;
