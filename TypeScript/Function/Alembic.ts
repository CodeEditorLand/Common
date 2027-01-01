/**
 * # Common/TypeScript/Function/Alembic: runtime constructors and views for alembic flows, the Alembic Register and the benchmark.
 *
 * @module Function/Alembic
 *
 * ## Contract
 *
 * - Mirrors Rust Carrier::AlembicModel: CreateAlembicFlow builds one
 *   Container<AlembicFlowKind> over CreateContainer with default ratios and Declared state;
 *   WithTouched/WithRestatement/WithGeneralized/WithReuseLink/WithWitness/WithTravel/
 *   WithGeneticDistance/WithConsolidation/WithDeletion/WithFollowUp/WithState return updated flows.
 * - CreateAlembicRegister builds the one ordered register view keyed by FlowID;
 *   RegisterAlembicFlow/GetAlembicFlow/ContainsAlembicFlow/AlembicRegisterLength/
 *   AlembicRegisterIsEmpty/AlembicRegisterFlows/AlembicRegisterIDs/
 *   AlembicFlowsByTransformation/AlembicFlowsByOwner/AlembicFlowsByState are its typed operations.
 * - AlembicRegisterTravel/AlembicRegisterGeneticDistance/AlembicRegisterReuse/
 *   AlembicRegisterConsolidations/AlembicRegisterDeletions/AlembicRegisterMeasure/
 *   AlembicRegisterBenchmark/ToAlembicBenchmarkReport project the same ratios and 1 flow = 1 C
 *   ContainerMeasure the Rust owner computes; AlembicScore and AlembicBenchmarkIsAligned derive
 *   the same travel-weighted score and alignment predicate.
 * - ValidateAlembicFlow/ValidateAlembicRegister/ValidateAlembicBenchmark and
 *   ValidateAlembicBenchmarkReport enforce the same structural and ratio laws as Rust.
 * - All rows reuse Function/Container.ts and Interface/Alembic.ts; no parallel table or root exists.
 *
 * ## Limits
 *
 * - Pure constructors and in-memory views; no persistence, timers or transport.
 * - The closed Alembic law rows A1-A8 stay with Rust Carrier::LawModel; this mirror validates
 *   structure, ratios and benchmark alignment only.
 */

import type {
	AlembicBenchmark,
	AlembicBenchmarkReport,
	AlembicBenchmarkReportKind,
	AlembicFlow,
	AlembicFlowKind,
	AlembicFlowRow,
	AlembicRegister,
	AlembicRegisterKind,
	AlembicTransformation as AlembicTransformationType,
} from "../Interface/Alembic.js";
import type {
	ContainerCount,
	ContainerMeasure,
	ContainerRatio,
	ContainerScore,
	NoticeStatus,
} from "../Interface/Container.js";
import type { TypeRelationRow } from "../Interface/Ontology.js";
import {
	CreateContainer,
	CreateContainerMeasure,
	CreateContainerRatio,
	CreateContainerScore,
	ToContainerCount,
	ToContainerWeight,
} from "./Container.js";

/** Zero Container ratio (0/0). */
const ZeroRatio = (): ContainerRatio =>
	CreateContainerRatio(ToContainerCount(0), ToContainerCount(0));

/** Ratio value; zero for an empty denominator (mirrors Rust ContainerRatio::Ratio). */
export const AlembicRatioValue = (Ratio: ContainerRatio): number =>
	Ratio.Denominator === 0 ? 0 : Ratio.Numerator / Ratio.Denominator;

/** Build one alembic flow with default ratios and Declared state (mirrors AlembicFlow::New). */
export const CreateAlembicFlow = (
	FlowID: string,

	Name: string,

	Transformation: AlembicTransformationType,

	Source: string,

	Target: string,

	Owner: string,
): AlembicFlow =>
	CreateContainer<AlembicFlowKind>(
		FlowID,

		{
			CanonicalRestatement: "",
			Consolidations: [],
			Deletions: [],
			FlowID,
			FollowUps: [],
			Generalized: "",
			GeneticDistance: ZeroRatio(),
			Name,
			Owner,
			Preserved: false,
			ReuseLinks: [],
			Source,
			State: "Declared",
			Target,
			Touched: [],
			Transformation,
			Travel: ZeroRatio(),
			Witness: "",
		},

		{ Status: "Declared" },
	);

/** Return a flow with a patched body row, preserving identity and lifecycle status. */
const UpdateAlembicFlow = (
	Flow: AlembicFlow,

	Patch: Partial<AlembicFlowRow>,
): AlembicFlow =>
	CreateContainer<AlembicFlowKind>(
		Flow.NoticeID,

		{ ...Flow.Body, ...Patch },

		{ Status: Flow.Status },
	);

/** Add one touched file/type/flow identity. */
export const WithTouched = (Flow: AlembicFlow, Touched: string): AlembicFlow =>
	UpdateAlembicFlow(Flow, { Touched: [...Flow.Body.Touched, Touched] });

/** Set the canonical Container/Carrier/Ontology restatement. */
export const WithRestatement = (
	Flow: AlembicFlow,

	Restatement: string,
): AlembicFlow =>
	UpdateAlembicFlow(Flow, { CanonicalRestatement: Restatement });

/** Set the generalized reusable type/framework. */
export const WithGeneralized = (
	Flow: AlembicFlow,

	Generalized: string,
): AlembicFlow => UpdateAlembicFlow(Flow, { Generalized });

/** Add one typed reuse link row. */
export const WithReuseLink = (
	Flow: AlembicFlow,

	Relation: TypeRelationRow,
): AlembicFlow =>
	UpdateAlembicFlow(Flow, {
		ReuseLinks: [...Flow.Body.ReuseLinks, Relation],
	});

/** Set the preservation witness and preserved flag. */
export const WithWitness = (
	Flow: AlembicFlow,

	Preserved: boolean,

	Witness: string,
): AlembicFlow => UpdateAlembicFlow(Flow, { Preserved, Witness });

/** Set the travel ratio (reused realizations / possible contexts). */
export const WithTravel = (
	Flow: AlembicFlow,

	Numerator: number,

	Denominator: number,
): AlembicFlow =>
	UpdateAlembicFlow(Flow, {
		Travel: CreateContainerRatio(
			ToContainerCount(Numerator),

			ToContainerCount(Denominator),
		),
	});

/** Set the genetic-distance ratio (divergent or duplicated concepts / total concepts). */
export const WithGeneticDistance = (
	Flow: AlembicFlow,

	Numerator: number,

	Denominator: number,
): AlembicFlow =>
	UpdateAlembicFlow(Flow, {
		GeneticDistance: CreateContainerRatio(
			ToContainerCount(Numerator),

			ToContainerCount(Denominator),
		),
	});

/** Add one consolidation entry. */
export const WithConsolidation = (
	Flow: AlembicFlow,

	Consolidation: string,
): AlembicFlow =>
	UpdateAlembicFlow(Flow, {
		Consolidations: [...Flow.Body.Consolidations, Consolidation],
	});

/** Add one deletion entry. */
export const WithDeletion = (
	Flow: AlembicFlow,

	Deletion: string,
): AlembicFlow =>
	UpdateAlembicFlow(Flow, { Deletions: [...Flow.Body.Deletions, Deletion] });

/** Add one shared follow-up task identity. */
export const WithFollowUp = (
	Flow: AlembicFlow,

	FollowUp: string,
): AlembicFlow =>
	UpdateAlembicFlow(Flow, { FollowUps: [...Flow.Body.FollowUps, FollowUp] });

/** Set the canonical lifecycle state. */
export const WithState = (
	Flow: AlembicFlow,

	State: NoticeStatus,
): AlembicFlow => UpdateAlembicFlow(Flow, { State });

/** Whether the flow is preserved and implemented/reachable/verified (mirrors AlembicFlow::Is_Complete). */
export const AlembicFlowIsComplete = (Flow: AlembicFlow): boolean =>
	Flow.Body.Preserved &&
	(Flow.Body.State === "Implemented" ||
		Flow.Body.State === "Reachable" ||
		Flow.Body.State === "Verified");

/** Count this flow as one Container unit (1 C). */
export const AlembicFlowContainerCount = (_Flow: AlembicFlow): ContainerCount =>
	ToContainerCount(1);

/** Build the empty canonical alembic register view (mirrors AlembicRegister::New). */
export const CreateAlembicRegister = (): AlembicRegister =>
	CreateContainer<AlembicRegisterKind>("AlembicRegister:Land", {
		Flows: new Map<string, AlembicFlow>(),
		Name: "Alembic",
		RegisterID: "AlembicRegister:Land",
	});

/** Insert or replace one alembic flow keyed by its FlowID. */
export const RegisterAlembicFlow = (
	Register: AlembicRegister,

	Flow: AlembicFlow,
): AlembicRegister => {
	const Flows = new Map<string, AlembicFlow>(Register.Body.Flows);

	Flows.set(Flow.Body.FlowID, Flow);

	return CreateContainer<AlembicRegisterKind>(
		Register.NoticeID,

		{ ...Register.Body, Flows },

		{ Status: Register.Status },
	);
};

/** Builder form of RegisterAlembicFlow. */
export const WithAlembicFlow = RegisterAlembicFlow;

/** Look up one alembic flow by FlowID. */
export const GetAlembicFlow = (
	Register: AlembicRegister,

	FlowID: string,
): AlembicFlow | undefined => Register.Body.Flows.get(FlowID);

/** Whether one alembic flow exists for a FlowID. */
export const ContainsAlembicFlow = (
	Register: AlembicRegister,

	FlowID: string,
): boolean => Register.Body.Flows.has(FlowID);

/** Number of alembic flows. */
export const AlembicRegisterLength = (Register: AlembicRegister): number =>
	Register.Body.Flows.size;

/** Whether the register holds no alembic flows. */
export const AlembicRegisterIsEmpty = (Register: AlembicRegister): boolean =>
	Register.Body.Flows.size === 0;

/** Every alembic flow in ordered FlowID order. */
export const AlembicRegisterFlows = (
	Register: AlembicRegister,
): readonly AlembicFlow[] =>
	[...Register.Body.Flows.values()].sort((Left, Right) =>
		Left.Body.FlowID < Right.Body.FlowID
			? -1
			: Left.Body.FlowID > Right.Body.FlowID
				? 1
				: 0,
	);

/** Every registered FlowID in ordered order. */
export const AlembicRegisterIDs = (
	Register: AlembicRegister,
): readonly string[] =>
	AlembicRegisterFlows(Register).map((Flow) => Flow.Body.FlowID);

/** Flows applying one closed alembic transformation. */
export const AlembicFlowsByTransformation = (
	Register: AlembicRegister,

	Transformation: AlembicTransformationType,
): readonly AlembicFlow[] =>
	AlembicRegisterFlows(Register).filter(
		(Flow) => Flow.Body.Transformation === Transformation,
	);

/** Flows owned by one owner. */
export const AlembicFlowsByOwner = (
	Register: AlembicRegister,

	Owner: string,
): readonly AlembicFlow[] =>
	AlembicRegisterFlows(Register).filter((Flow) => Flow.Body.Owner === Owner);

/** Flows in one canonical lifecycle state. */
export const AlembicFlowsByState = (
	Register: AlembicRegister,

	State: NoticeStatus,
): readonly AlembicFlow[] =>
	AlembicRegisterFlows(Register).filter((Flow) => Flow.Body.State === State);

/** Sum one ratio slot over every flow (disjoint-set additivity). */
const SumAlembicRatio = (
	Flows: readonly AlembicFlow[],

	Pick: (Flow: AlembicFlow) => ContainerRatio,
): ContainerRatio => {
	let Numerator = 0;

	let Denominator = 0;

	for (const Flow of Flows) {
		const Ratio = Pick(Flow);

		Numerator += Ratio.Numerator;

		Denominator += Ratio.Denominator;
	}

	return CreateContainerRatio(
		ToContainerCount(Numerator),

		ToContainerCount(Denominator),
	);
};

/** Aggregate travel ratio: reused realizations / possible contexts. */
export const AlembicRegisterTravel = (
	Register: AlembicRegister,
): ContainerRatio =>
	SumAlembicRatio(AlembicRegisterFlows(Register), (Flow) => Flow.Body.Travel);

/** Aggregate genetic-distance ratio: divergent or duplicated concepts / total concepts. */
export const AlembicRegisterGeneticDistance = (
	Register: AlembicRegister,
): ContainerRatio =>
	SumAlembicRatio(
		AlembicRegisterFlows(Register),

		(Flow) => Flow.Body.GeneticDistance,
	);

/** Reuse ratio: flows carrying at least one typed reuse link / all flows. */
export const AlembicRegisterReuse = (
	Register: AlembicRegister,
): ContainerRatio => {
	const Flows = AlembicRegisterFlows(Register);

	const Reused = Flows.filter(
		(Flow) => Flow.Body.ReuseLinks.length > 0,
	).length;

	return CreateContainerRatio(
		ToContainerCount(Reused),

		ToContainerCount(Flows.length),
	);
};

/** Total consolidations recorded across flows. */
export const AlembicRegisterConsolidations = (
	Register: AlembicRegister,
): ContainerCount =>
	ToContainerCount(
		AlembicRegisterFlows(Register).reduce(
			(Total, Flow) => Total + Flow.Body.Consolidations.length,

			0,
		),
	);

/** Total deletions recorded across flows. */
export const AlembicRegisterDeletions = (
	Register: AlembicRegister,
): ContainerCount =>
	ToContainerCount(
		AlembicRegisterFlows(Register).reduce(
			(Total, Flow) => Total + Flow.Body.Deletions.length,

			0,
		),
	);

/** Measure the register in Container units (1 flow = 1 C). */
export const AlembicRegisterMeasure = (
	Register: AlembicRegister,
): ContainerMeasure => {
	const Flows = AlembicRegisterFlows(Register);

	const Total = Flows.length;

	const Covered = Flows.filter(
		(Flow) =>
			Flow.Body.Travel.Numerator <= Flow.Body.Travel.Denominator &&
			Flow.Body.GeneticDistance.Numerator <=
				Flow.Body.GeneticDistance.Denominator &&
			Flow.Body.CanonicalRestatement.trim().length > 0,
	).length;

	const Fulfilled = Flows.filter((Flow) =>
		AlembicFlowIsComplete(Flow),
	).length;

	const Disabled = Flows.filter(
		(Flow) => Flow.Body.State === "Disabled",
	).length;

	const Weight = Flows.reduce(
		(Sum, Flow) => Sum + Flow.Body.ReuseLinks.length,

		0,
	);

	const Travel = AlembicRegisterTravel(Register);

	const Distance = AlembicRegisterGeneticDistance(Register);

	const Score = Math.min(
		100,

		Math.max(
			0,

			AlembicRatioValue(Travel) * (1 - AlembicRatioValue(Distance)) * 100,
		),
	);

	return CreateContainerMeasure(
		ToContainerCount(Total),

		ToContainerWeight(Weight),

		CreateContainerRatio(
			ToContainerCount(Covered),

			ToContainerCount(Total),
		),

		CreateContainerRatio(
			ToContainerCount(Fulfilled),

			ToContainerCount(Total),
		),

		CreateContainerScore(Score, ToContainerWeight(Weight)),

		ToContainerCount(Disabled),
	);
};

/** Compute the travel/genetic-distance benchmark over every flow. */
export const AlembicRegisterBenchmark = (
	Register: AlembicRegister,
): AlembicBenchmark => {
	const Flows = AlembicRegisterFlows(Register);

	return {
		Complete: Flows.every((Flow) => AlembicFlowIsComplete(Flow)),

		Consolidations: AlembicRegisterConsolidations(Register),

		Deletions: AlembicRegisterDeletions(Register),

		Flows: ToContainerCount(Flows.length),

		GeneticDistance: AlembicRegisterGeneticDistance(Register),

		Measure: AlembicRegisterMeasure(Register),

		Reuse: AlembicRegisterReuse(Register),

		Travel: AlembicRegisterTravel(Register),
	};
};

/** Project the benchmark to a typed report Container row. */
export const ToAlembicBenchmarkReport = (
	Register: AlembicRegister,
): AlembicBenchmarkReport =>
	CreateContainer<AlembicBenchmarkReportKind>(
		"AlembicBenchmarkReport:Land",

		{
			Benchmark: AlembicRegisterBenchmark(Register),
			Evidence:
				"static alembic register benchmark (verification deferred)",
			Owner: "AlembicRegister",
			ReportID: "AlembicBenchmarkReport:Land",
			State: "Implemented",
		},

		{ Status: "Implemented" },
	);

/** Alembicness score (0..=100): travel weighted by preserved generality (1 - genetic distance). */
export const AlembicScore = (Benchmark: AlembicBenchmark): ContainerScore =>
	CreateContainerScore(
		Math.min(
			100,

			Math.max(
				0,

				AlembicRatioValue(Benchmark.Travel) *
					(1 - AlembicRatioValue(Benchmark.GeneticDistance)) *
					100,
			),
		),

		Benchmark.Measure.Weight,
	);

/** Whether travel is high and genetic distance is low in ContainerRatio terms. */
export const AlembicBenchmarkIsAligned = (
	Benchmark: AlembicBenchmark,
): boolean =>
	AlembicRatioValue(Benchmark.Travel) >= 0.5 &&
	AlembicRatioValue(Benchmark.GeneticDistance) <= 0.5 &&
	ValidateAlembicBenchmark(Benchmark).length === 0;

/** Validate one alembic flow body: required slots, preservation witness, ratio laws and typed links. */
export const ValidateAlembicFlow = (Flow: AlembicFlow): readonly string[] => {
	const Errors: string[] = [];

	const Body = Flow.Body;

	if (Body.FlowID.trim().length === 0)
		Errors.push("alembic-flow: FlowID must not be empty");

	if (Body.Name.trim().length === 0)
		Errors.push("alembic-flow: Name must not be empty");

	if (Body.Owner.trim().length === 0)
		Errors.push("alembic-flow: Owner must not be empty");

	if (Body.Source.trim().length === 0 || Body.Target.trim().length === 0)
		Errors.push(
			`alembic-flow: ${Body.FlowID} needs Source and Target identities`,
		);

	if (Body.CanonicalRestatement.trim().length === 0)
		Errors.push(
			`alembic-flow: ${Body.FlowID} needs a canonical restatement`,
		);

	if (Body.Generalized.trim().length === 0)
		Errors.push(
			`alembic-flow: ${Body.FlowID} needs a generalized reusable type/framework`,
		);

	if (Body.Touched.length === 0)
		Errors.push(`alembic-flow: ${Body.FlowID} touches no file/type/flow`);

	if (Body.Preserved && Body.Witness.trim().length === 0)
		Errors.push(
			`alembic-flow: ${Body.FlowID} cannot preserve semantics without a witness`,
		);

	if (Body.Travel.Numerator > Body.Travel.Denominator)
		Errors.push(
			`alembic-flow: ${Body.FlowID} travel numerator exceeds denominator`,
		);

	if (Body.GeneticDistance.Numerator > Body.GeneticDistance.Denominator)
		Errors.push(
			`alembic-flow: ${Body.FlowID} genetic-distance numerator exceeds denominator`,
		);

	if (Body.Consolidations.some((Each) => Each.trim().length === 0))
		Errors.push(
			`alembic-flow: ${Body.FlowID} has an empty consolidation entry`,
		);

	if (Body.Deletions.some((Each) => Each.trim().length === 0))
		Errors.push(`alembic-flow: ${Body.FlowID} has an empty deletion entry`);

	if (Body.FollowUps.some((Each) => Each.trim().length === 0))
		Errors.push(
			`alembic-flow: ${Body.FlowID} has an empty follow-up entry`,
		);

	if (
		(Body.State === "Missing" || Body.State === "Stub") &&
		Body.FollowUps.length === 0
	)
		Errors.push(
			`alembic-flow: ${Body.FlowID} is unresolved and names no shared follow-up`,
		);

	return Errors;
};

/** Validate one alembic register: non-empty identity/name, keyed flows and every flow valid. */
export const ValidateAlembicRegister = (
	Register: AlembicRegister,
): readonly string[] => {
	const Errors: string[] = [];

	if (Register.Body.RegisterID.trim().length === 0)
		Errors.push("alembic-register: RegisterID must not be empty");

	if (Register.Body.Name.trim().length === 0)
		Errors.push("alembic-register: Name must not be empty");

	for (const [Key, Flow] of Register.Body.Flows) {
		if (Key !== Flow.Body.FlowID)
			Errors.push(
				`alembic-register: flow ${Flow.Body.FlowID} is keyed by ${Key}`,
			);

		Errors.push(...ValidateAlembicFlow(Flow));
	}

	return Errors;
};

/** Validate one benchmark value: ratios, ratio laws, measure count and score. */
export const ValidateAlembicBenchmark = (
	Benchmark: AlembicBenchmark,
): readonly string[] => {
	const Errors: string[] = [];

	if (Benchmark.Travel.Numerator > Benchmark.Travel.Denominator)
		Errors.push("alembic-benchmark: travel numerator exceeds denominator");

	if (
		Benchmark.GeneticDistance.Numerator >
		Benchmark.GeneticDistance.Denominator
	)
		Errors.push(
			"alembic-benchmark: genetic-distance numerator exceeds denominator",
		);

	if (Benchmark.Reuse.Numerator > Benchmark.Reuse.Denominator)
		Errors.push("alembic-benchmark: reuse numerator exceeds denominator");

	if (Benchmark.Measure.Count !== Benchmark.Flows)
		Errors.push(
			`alembic-benchmark: measure count ${Benchmark.Measure.Count} does not match flows ${Benchmark.Flows}`,
		);

	const Score = AlembicScore(Benchmark);

	if (!Number.isFinite(Score.Score) || Score.Score < 0 || Score.Score > 100)
		Errors.push("container-score: score must be finite and within 0..=100");

	return Errors;
};

/** Validate one benchmark report row. */
export const ValidateAlembicBenchmarkReport = (
	Report: AlembicBenchmarkReport,
): readonly string[] => {
	const Errors: string[] = [];

	if (Report.Body.ReportID.trim().length === 0)
		Errors.push("alembic-benchmark-report: ReportID must not be empty");

	if (Report.Body.Owner.trim().length === 0)
		Errors.push("alembic-benchmark-report: Owner must not be empty");

	Errors.push(...ValidateAlembicBenchmark(Report.Body.Benchmark));

	return Errors;
};
