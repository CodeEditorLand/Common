/**
 * # Common/TypeScript/Interface/Container/Measurement: Container is the single unit of measurement.
 *
 * @module Interface/Container/Measurement
 *
 * ## Contract
 *
 * - 1 Container = 1 C (ContainerUnit "C"); every quantity is Container-typed:
 *   ContainerCount, ContainerWeight, ContainerQuantity<Dimension>, ContainerRatio,
 *   ContainerRate, ContainerScore, ContainerMeasure, ContainerRange, ContainerDelta,
 *   ContainerSample, ContainerSeries, ContainerHistogram, ContainerDistribution.
 * - ContainerDimension is the closed dimension family (Count, Weight, Coverage,
 *   Fulfillment, Impact, Progress, Capacity, Budget, Quota, Cost, Score, Rate,
 *   Span, Delta); count and weight are distinct branded numbers and never mix
 *   without an explicit conversion.
 * - ContainerMeasure is the canonical Measure slot payload (Unit, Count, Weight,
 *   Coverage, Fulfillment, SupportScore, Disabled); MeasureFields is deleted and
 *   has no TS alias.
 * - Coverage = Covered Containers / Required Containers; Fulfillment = Fulfilled
 *   Containers / Required Containers; Progress = Done Containers / Total Containers.
 *
 * ## Limits
 *
 * - Value constructors live in Function/Container.ts; this module is type-only.
 */

declare const ContainerCountBrand: unique symbol;

declare const ContainerWeightBrand: unique symbol;

/** The single unit of measurement: one Container is one C. */
export type ContainerUnit = "C";

/** Non-negative whole Container count (1 C per Container). */
export type ContainerCount = number & {
	readonly [ContainerCountBrand]: "ContainerCount";
};

/** Non-negative Container weight. */
export type ContainerWeight = number & {
	readonly [ContainerWeightBrand]: "ContainerWeight";
};

/** Closed measurement dimension family. */
export type ContainerDimension =
	| "Count"
	| "Weight"
	| "Coverage"
	| "Fulfillment"
	| "Impact"
	| "Progress"
	| "Capacity"
	| "Budget"
	| "Quota"
	| "Cost"
	| "Score"
	| "Rate"
	| "Span"
	| "Delta";

/** Closed ContainerDimension labels in stable order. */
export const ContainerDimension: {
	readonly Count: "Count";

	readonly Weight: "Weight";

	readonly Coverage: "Coverage";

	readonly Fulfillment: "Fulfillment";

	readonly Impact: "Impact";

	readonly Progress: "Progress";

	readonly Capacity: "Capacity";

	readonly Budget: "Budget";

	readonly Quota: "Quota";

	readonly Cost: "Cost";

	readonly Score: "Score";

	readonly Rate: "Rate";

	readonly Span: "Span";

	readonly Delta: "Delta";

	readonly All: readonly ContainerDimension[];
} = {
	All: [
		"Count",

		"Weight",

		"Coverage",

		"Fulfillment",

		"Impact",

		"Progress",

		"Capacity",

		"Budget",

		"Quota",

		"Cost",

		"Score",

		"Rate",

		"Span",

		"Delta",
	],

	Budget: "Budget",

	Capacity: "Capacity",

	Cost: "Cost",

	Count: "Count",

	Coverage: "Coverage",

	Delta: "Delta",

	Fulfillment: "Fulfillment",

	Impact: "Impact",

	Progress: "Progress",

	Quota: "Quota",

	Rate: "Rate",

	Score: "Score",

	Span: "Span",

	Weight: "Weight",
};

/** Typed ratio of two Container counts. */
export interface ContainerRatio {
	readonly Numerator: ContainerCount;

	readonly Denominator: ContainerCount;
}

/** Typed quantity in one closed dimension (count + weight). */
export interface ContainerQuantity<
	Dimension extends ContainerDimension = "Count",
> {
	readonly Dimension: Dimension;

	readonly Count: ContainerCount;

	readonly Weight: ContainerWeight;
}

/** Inclusive-start, exclusive-end Container range/span/window. */
export interface ContainerRange {
	readonly Start: ContainerCount;

	readonly End: ContainerCount;
}

/** Typed delta over Containers. */
export interface ContainerDelta {
	readonly Added: ContainerCount;

	readonly Removed: ContainerCount;

	readonly Changed: ContainerCount;
}

/** Typed rate: count over a Container span. */
export interface ContainerRate {
	readonly Count: ContainerCount;

	readonly Span: ContainerRange;
}

/** Typed weighted Container score (0..=100). */
export interface ContainerScore {
	readonly Score: number;

	readonly Weight: ContainerWeight;
}

/** Canonical typed Measure slot payload: unit, count, weight, coverage, fulfillment, support score, disabled. */
export interface ContainerMeasure {
	readonly Unit: ContainerUnit;

	readonly Count: ContainerCount;

	readonly Weight: ContainerWeight;

	readonly Coverage: ContainerRatio;

	readonly Fulfillment: ContainerRatio;

	readonly SupportScore: ContainerScore;

	readonly Disabled: ContainerCount;
}

/** Typed measurement sample for one dimension. */
export interface ContainerSample {
	readonly Dimension: ContainerDimension;

	readonly Value: ContainerCount;

	readonly Weight: ContainerWeight;
}

/** Typed series of samples for one dimension. */
export interface ContainerSeries {
	readonly Dimension: ContainerDimension;

	readonly Samples: readonly ContainerSample[];
}

/** Typed histogram over Container ranges. */
export interface ContainerHistogram {
	readonly Dimension: ContainerDimension;

	readonly Buckets: readonly ContainerRange[];

	readonly Counts: readonly ContainerCount[];
}

/** Typed distribution over Container dimensions. */
export interface ContainerDistribution {
	readonly Dimension: ContainerDimension;

	readonly Histogram: ContainerHistogram;
}
