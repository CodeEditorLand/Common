/**
 * # Common/TypeScript/Function/EffectLedger.ts: runtime user-visible effect ledger and double-effect detector.
 *
 * @module Function/EffectLedger
 *
 * ## Contract
 *
 * - `EffectKinds` is the closed set of user-visible effect kinds: `EditApplied`, `WorkspaceEdit`, `Dialog`, `Toast`, `CommandExecuted`, `FileStaged` and `ProviderRegistered`; `EffectKind` is its union type.
 * - `RecordEffect(Kind, Detail)`: records one applied effect for a correlation/request. `Detail.requestId` (or `correlationId`, else `id`/`handle`, else `"uncorrelated"`) is the correlation key and `Detail.id` (or `handle`, else the correlation) is the target. An identical `(Kind, requestId, id)` record increments the retained entry's `count` (duplicate evidence) instead of appending a second entry; `Detail.count` defaults to one.
 * - `CountEffect(Kind, RequestID) -> number`: retained total for one kind and correlation.
 * - `SnapshotEffectLedger() -> EffectLedgerSnapshot`: `{ schema: "land.effect-ledger/1", capacity, entries, counters, duplicates, evicted }` with aggregated counters and `count > 1` duplicates.
 * - `EffectLedgerViolations() -> EffectLedgerViolation[]`: every counter whose total is not one (`count-not-one`) plus every duplicate target (`duplicate-id`).
 * - `ClearEffectLedger()`: drops every entry, the eviction counter and the mirrored conformance arrays.
 * - `InstallEffectLedger()`: attaches the ledger to `globalThis.__LAND_CONFORMANCE__.effects`; the mirror is created only when `__LAND_CONFORMANCE__` already exists or `__LAND_CONFORMANCE_ENABLED__ === true`, so production never grows a conformance global.
 * - Conformance mirror: every record is also appended once to the matching top-level array - `Toast` to `notifications`, `Dialog` to `dialogs`, `CommandExecuted` to `commands` - with `kind`, `requestId`, `correlationId`, `id`, `count` and the optional `message`/`title` (never a payload or secret). `commands` entries carry `command`/`commandId` so the existing `Ledger_Count(ledger, Some(commandId))` filter matches.
 * - `MUST` stay bounded: at most `EffectLedgerCapacity` entries (oldest evicted first) and at most `EffectLedgerTextLimit` characters retained per identifier. Recording never throws.
 *
 * ## Limits
 *
 * - One renderer/process ledger shared through `globalThis.__LAND_EFFECT_LEDGER__`; cross-process aggregation is the probe's job (Mountain DebugREPL `effects` form).
 * - Identical `(Kind, requestId, id)` records merge into one entry with a count; a double effect with a different target stays a separate entry and is caught by the `count-not-one` counter check.
 * - The conformance mirror only sees records made in this JS realm; the run-scoped fixture must create `__LAND_CONFORMANCE__` (or set `__LAND_CONFORMANCE_ENABLED__`) before assertions run.
 */

import type {
	Container,
	ContainerCount,
	Kind,
	NoFacets,
} from "../Interface/Container.js";
import {
	CreateContainer,
	DefaultContainerMeasure,
	ToContainerCount,
} from "./Container.js";

/** Closed set of user-visible effect kinds in catalog order. */
export const EffectKinds = [
	"EditApplied",

	"WorkspaceEdit",

	"Dialog",

	"Toast",

	"CommandExecuted",

	"FileStaged",

	"ProviderRegistered",
] as const;

/** Typed user-visible effect kind. */
export type EffectKind = (typeof EffectKinds)[number];

/** Schema identifier of the ledger snapshot. */
export const EffectLedgerSchema = "land.effect-ledger/1" as const;

/** Maximum retained entries in the process-wide ledger. */
export const EffectLedgerCapacity = 1024;

/** Maximum characters retained for one correlation or target identifier. */
export const EffectLedgerTextLimit = 256;

/** Optional detail supplied when recording one effect. */
export interface EffectDetail {
	/** Correlation/request identifier. */
	readonly requestId?: string;

	/** Alias for `requestId`. */
	readonly correlationId?: string;

	/** Effect target (document URI, command id, provider handle, path). */
	readonly id?: string;

	/** Alias for `id` (provider handle). */
	readonly handle?: string;

	/** Multiplicity of this record (default one). */
	readonly count?: number;

	/** Optional toast/dialog message retained for the conformance mirror. */
	readonly message?: string;

	/** Optional dialog title retained for the conformance mirror. */
	readonly title?: string;
}

/** Typed body of one retained effect entry Container row. */
export interface EffectEntryBody {
	/** Effect kind. */
	readonly kind: EffectKind;

	/** Correlation/request identifier. */
	readonly requestId: string;

	/** Alias of the correlation identifier when supplied. */
	readonly correlationId?: string;

	/** Effect target. */
	readonly id: string;
}

/** Kind schema of one retained effect entry Container row. */
export interface EffectEntryKind extends Kind {
	readonly Body: EffectEntryBody;

	readonly Name: "EffectEntry";

	readonly Facets: NoFacets;
}

/** One retained effect entry Container row; multiplicity is Measure.Count (ContainerCount). */
export type EffectEntry = Container<EffectEntryKind>;

/** External wire projection of one retained effect entry (lowercase wire keys). */
export interface EffectEntryWire {
	/** Effect kind. */
	readonly kind: EffectKind;

	/** Correlation/request identifier. */
	readonly requestId: string;

	/** Alias of the correlation identifier when supplied. */
	readonly correlationId?: string;

	/** Effect target. */
	readonly id: string;

	/** Multiplicity of identical records. */
	readonly count: number;
}

/** Count of one effect entry row (Measure.Count). */
const EffectEntryCount = (Entry: EffectEntry): number =>
	Number((Entry.Measure as { readonly Count?: number }).Count ?? 0);

/** Project one effect entry row to its external wire shape. */
const EffectEntryWireOf = (Entry: EffectEntry): EffectEntryWire => ({
	kind: Entry.Body.kind,
	requestId: Entry.Body.requestId,
	...(Entry.Body.correlationId === undefined
		? {}
		: { correlationId: Entry.Body.correlationId }),
	id: Entry.Body.id,
	count: EffectEntryCount(Entry),
});

/** One aggregated counter row. */
export interface EffectCounter {
	/** Effect kind. */
	readonly kind: EffectKind;

	/** Correlation/request identifier. */
	readonly requestId: string;

	/** Total retained count. */
	readonly count: number;
}

/** One duplicate-target row. */
export interface EffectDuplicate {
	/** Effect kind. */
	readonly kind: EffectKind;

	/** Correlation/request identifier. */
	readonly requestId: string;

	/** Effect target. */
	readonly id: string;

	/** Multiplicity of identical records. */
	readonly count: number;
}

/** One expected-once violation. */
export interface EffectLedgerViolation {
	/** Effect kind. */
	readonly kind: EffectKind;

	/** Correlation/request identifier. */
	readonly requestId: string;

	/** Effect target, for duplicate-id rows. */
	readonly id?: string;

	/** Observed count. */
	readonly count: number;

	/** `count-not-one` or `duplicate-id`. */
	readonly reason: "count-not-one" | "duplicate-id";
}

/** External wire snapshot of the ledger. */
export interface EffectLedgerSnapshot {
	/** Schema identifier. */
	readonly schema: typeof EffectLedgerSchema;

	/** Entry capacity. */
	readonly capacity: number;

	/** Retained entries (external wire projection). */
	readonly entries: readonly EffectEntryWire[];

	/** Aggregated counters. */
	readonly counters: readonly EffectCounter[];

	/** Duplicate targets. */
	readonly duplicates: readonly EffectDuplicate[];

	/** Entries evicted at capacity. */
	readonly evicted: number;
}

interface LedgerState {
	readonly entries: EffectEntry[];

	evicted: number;
}

const StateKey = "__LAND_EFFECT_LEDGER__";

/** Clip one identifier to the ledger text bound. */
const Clip = (Value: unknown): string => {
	return (typeof Value === "string" ? Value.trim() : "").slice(
		0,

		EffectLedgerTextLimit,
	);
};

/** Normalize one correlation/target identifier, falling back to `Fallback`. */
const Normalize = (Value: unknown, Fallback: string): string => {
	return Clip(Value) || Clip(Fallback);
};

/** The process-wide ledger state. */
const LedgerState = (): LedgerState => {
	const Root = globalThis as any;

	let Current: LedgerState | undefined = Root[StateKey];

	if (!Current || !Array.isArray(Current.entries)) {
		Current = { entries: [], evicted: 0 };

		Root[StateKey] = Current;
	}

	return Current as LedgerState;
};

/** The conformance mirror object, created only when enabled or already present. */
const Conformance = (): any => {
	const Root = globalThis as any;

	const Existing = Root.__LAND_CONFORMANCE__;

	if (Existing && typeof Existing === "object") return Existing;

	if (Root.__LAND_CONFORMANCE_ENABLED__ !== true) return undefined;

	const Created: Record<string, unknown> = {};

	Root.__LAND_CONFORMANCE__ = Created;

	return Created;
};

/** Append one record to the matching conformance array when the mirror exists. */
const Mirror = (
	Target: any,

	Kind: EffectKind,

	RequestID: string,

	CorrelationID: string | undefined,

	ID: string,

	Increment: number,

	Detail: EffectDetail,
): void => {
	if (!Target) return;

	const State = LedgerState();

	const WireEntries = State.entries.map(EffectEntryWireOf);

	if (!Target.effects || typeof Target.effects !== "object") {
		Target.effects = { entries: WireEntries };
	} else {
		Target.effects.entries = WireEntries;
	}

	const Push = (Key: string, Record: Record<string, unknown>): void => {
		if (!Array.isArray(Target[Key])) Target[Key] = [];

		Target[Key].push(Record);
	};

	if (Kind === "Toast") {
		Push("notifications", {
			correlationId: CorrelationID,

			count: Increment,

			id: ID,

			kind: Kind,

			message: Detail.message,

			requestId: RequestID,
		});
	} else if (Kind === "Dialog") {
		Push("dialogs", {
			correlationId: CorrelationID,

			count: Increment,

			id: ID,

			kind: Kind,

			message: Detail.message,

			requestId: RequestID,

			title: Detail.title,
		});
	} else if (Kind === "CommandExecuted") {
		Push("commands", {
			command: ID,

			commandId: ID,

			correlationId: CorrelationID,

			count: Increment,

			id: ID,

			kind: Kind,

			requestId: RequestID,
		});
	}
};

/** Record one applied effect for a correlation/request. */
export const RecordEffect = (
	Kind: EffectKind,

	Detail: EffectDetail = {},
): void => {
	if (!(EffectKinds as readonly string[]).includes(Kind)) return;

	const RawCorrelation = Clip(Detail.requestId) || Clip(Detail.correlationId);

	const RequestID = Normalize(
		RawCorrelation || Clip(Detail.id) || Clip(Detail.handle),

		"uncorrelated",
	);

	const Target = Normalize(
		Clip(Detail.id) || Clip(Detail.handle),

		RequestID,
	);

	const CorrelationID = RawCorrelation || undefined;

	const Increment =
		typeof Detail.count === "number" &&
		Number.isFinite(Detail.count) &&
		Detail.count > 0
			? Math.floor(Detail.count)
			: 1;

	const State = LedgerState();

	const ExistingIndex = State.entries.findIndex(
		(Entry) =>
			Entry.Body.kind === Kind &&
			Entry.Body.requestId === RequestID &&
			Entry.Body.id === Target,
	);

	if (ExistingIndex >= 0) {
		const Existing = State.entries[ExistingIndex] as EffectEntry;

		State.entries[ExistingIndex] = CreateContainer<EffectEntryKind>(
			Existing.NoticeID,

			Existing.Body,

			{
				Measure: {
					...DefaultContainerMeasure(),
					Count: ToContainerCount(
						EffectEntryCount(Existing) + Increment,
					),
				},
			},
		);
	} else {
		if (State.entries.length >= EffectLedgerCapacity) {
			State.entries.shift();

			State.evicted += 1;
		}

		State.entries.push(
			CreateContainer<EffectEntryKind>(
				`Effect:${Kind}:${RequestID}:${Target}`,

				{
					kind: Kind,

					requestId: RequestID,

					...(CorrelationID ? { correlationId: CorrelationID } : {}),

					id: Target,
				},

				{
					Measure: {
						...DefaultContainerMeasure(),
						Count: ToContainerCount(Increment),
					},
				},
			),
		);
	}

	Mirror(
		Conformance(),

		Kind,

		RequestID,

		CorrelationID,

		Target,

		Increment,

		Detail,
	);
};

/** Retained total of `Kind` effects recorded for `RequestID`. */
export const CountEffect = (Kind: EffectKind, RequestID: string): number => {
	const Request = Clip(RequestID);

	return LedgerState()
		.entries.filter(
			(Entry) =>
				Entry.Body.kind === Kind && Entry.Body.requestId === Request,
		)
		.reduce((Total, Entry) => Total + EffectEntryCount(Entry), 0);
};

/** Snapshot of the ledger as external wire JSON. */
export const SnapshotEffectLedger = (): EffectLedgerSnapshot => {
	const State = LedgerState();

	const Counters: EffectCounter[] = [];

	for (const Kind of EffectKinds) {
		const Requests = Array.from(
			new Set(
				State.entries
					.filter((Entry) => Entry.Body.kind === Kind)
					.map((Entry) => Entry.Body.requestId),
			),
		).sort();

		for (const RequestID of Requests) {
			Counters.push({
				count: State.entries
					.filter(
						(Entry) =>
							Entry.Body.kind === Kind &&
							Entry.Body.requestId === RequestID,
					)
					.reduce(
						(Total, Entry) => Total + EffectEntryCount(Entry),

						0,
					),
				kind: Kind,
				requestId: RequestID,
			});
		}
	}

	return {
		capacity: EffectLedgerCapacity,

		counters: Counters,

		duplicates: State.entries
			.filter((Entry) => EffectEntryCount(Entry) > 1)
			.map((Entry) => ({
				count: EffectEntryCount(Entry),

				id: Entry.Body.id,

				kind: Entry.Body.kind,

				requestId: Entry.Body.requestId,
			})) satisfies EffectDuplicate[],

		entries: State.entries.map(EffectEntryWireOf),

		evicted: State.evicted,

		schema: EffectLedgerSchema,
	};
};

/** Every expected-once violation: non-one counters plus duplicate targets. */
export const EffectLedgerViolations = (): EffectLedgerViolation[] => {
	const Current = SnapshotEffectLedger();

	const Violations: EffectLedgerViolation[] = [];

	for (const Counter of Current.counters) {
		if (Counter.count !== 1) {
			Violations.push({
				count: Counter.count,

				kind: Counter.kind,

				reason: "count-not-one",

				requestId: Counter.requestId,
			});
		}
	}

	for (const Duplicate of Current.duplicates) {
		Violations.push({
			count: Duplicate.count,

			id: Duplicate.id,

			kind: Duplicate.kind,

			reason: "duplicate-id",

			requestId: Duplicate.requestId,
		});
	}

	return Violations;
};

/** Attach the ledger to the conformance mirror when it exists or is enabled. */
export const InstallEffectLedger = (): void => {
	const Target = Conformance();

	if (!Target) return;

	Target.effects = { entries: LedgerState().entries.map(EffectEntryWireOf) };
};

/** Clear every retained entry, the eviction counter and the mirrored arrays. */
export const ClearEffectLedger = (): void => {
	const State = LedgerState();

	State.entries.length = 0;

	State.evicted = 0;

	const Target = Conformance();

	if (!Target) return;

	Target.effects = { entries: State.entries.map(EffectEntryWireOf) };

	Target.notifications = [];

	Target.dialogs = [];

	Target.commands = [];
};
