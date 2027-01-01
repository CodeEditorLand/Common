/**
 * # Common/TypeScript/Function/RecordDiagnostic.ts: structured diagnostic events with stable codes, correlation and bounded counters.
 *
 * @module Function/RecordDiagnostic
 *
 * ## Contract
 *
 * - `DiagnosticEvent`, `DiagnosticEventCode`, `DiagnosticSeverity`,
 *   `DiagnosticEventSeverity`, `DiagnosticDefaultTemplate` and
 *   `RenderDiagnosticMessage` are generated from the single authored Rust
 *   table in `Substrate/Hosted/Source/Diagnostic/CodeRegistry.rs` and
 *   re-exported here from the compact generated
 *   `DiagnosticRegistry/Constants.ts`; the full `DiagnosticEventRegistry`
 *   (severity and one-line summary per code) and the message catalogs stay in
 *   `DiagnosticRegistry.ts` so startup never evaluates them.
 * - `RecordDiagnostic(<Code>, <Message>[, <Fields>[, <Correlation>]]) -> DiagnosticRecord`:
 *   normalizes one event (bounded message, bounded primitive fields, severity
 *   from the registry), merges the ambient correlation with the explicit one,
 *   stamps `TimestampMillis` from the configured `Clock` (wall-clock epoch
 *   milliseconds), updates bounded process-local counters and recent events,
 *   and forwards the Container row to the configured sink. It MUST NOT throw.
 *   The row is `Container<DiagnosticRecordKind>`; its typed fields live in
 *   `Record.Body` and the row identity is `NoticeID = Diagnostic:<Code>:<Sequence>`.
 *   `ReadDiagnostic` returns `Container<DiagnosticSnapshotKind>` with its typed
 *   fields in `Snapshot.Body`.
 * - `SetDiagnosticClock(<Clock> | undefined)`: injects the clock used for
 *   `TimestampMillis`; `undefined` restores the process `SystemClock`.
 * - `WithDiagnosticCorrelation(<Correlation>, <Action>)`: runs `Action` with the
 *   ambient correlation extended by `Correlation`, restoring the previous
 *   correlation in `finally`; nested calls inherit outer IDs and may override
 *   individual IDs.
 * - `RenderDiagnosticJSON(<Record>) -> string`: single-line canonical JSON with
 *   `timestampMillis`, `severity`, `code`, `message`, optional `sessionID`,
 *   `runID`, `requestID`, and sorted `fields`.
 * - `RenderDiagnosticText(<Record>) -> string`: human-readable
 *   `[SEVERITY] code "message" ...` line with JSON-quoted field and ID values.
 * - `ReadDiagnostic(<Code>?)`: defensive snapshot of `Total`, `Dropped`,
 *   `Distinct`, `Counters` and `Recent`; `ResetDiagnostic()` clears counters,
 *   recent events and the ambient correlation.
 * - `SetDiagnosticSink(<Sink> | undefined)`: replaces the output sink; the
 *   default sink renders human-readable text to `console.warn`/`info`/`debug`
 *   by severity.
 * - `RecordDiagnosticDefault(<Code>[, <Fields>[, <Correlation>]])` records the
 *   same record with the message rendered from the code's generated default
 *   template in `DiagnosticDefaultTemplate`.
 *
 * ## Limits
 *
 * - Process-local only; no persistence, timers, stack capture or transport.
 *   Timestamps come from the injected `Clock` (default `SystemClock`), so tests
 *   can inject `CreateManualClock` for deterministic readings.
 * - At most `MaximumDiagnosticCode` distinct codes and `MaximumDiagnosticRecent`
 *   recent events are retained; overflow increments `Dropped` while existing
 *   codes still aggregate. The sink still receives every event.
 * - Correlation is ambient module state: interleaved asynchronous scopes that
 *   must not share correlation pass it explicitly to `RecordDiagnostic`.
 * - Field values are strings, finite numbers or booleans; other values are
 *   dropped. Keys are sorted in both renderers for deterministic output.
 */

import { SystemClock, type Clock } from "./Clock.js";

import { CreateContainer } from "./Container.js";

import type { Container, Kind, NoFacets } from "../Interface/Container.js";

import {
	DiagnosticEventSeverity,
	RenderDiagnosticMessage,
	type DiagnosticEventCode,
	type DiagnosticSeverity,
} from "./DiagnosticRegistry/Constants.js";

export * from "./DiagnosticRegistry/Constants.js";

/** Primitive field value retained on a diagnostic record. */
export type DiagnosticFieldValue = string | number | boolean;

/** Caller-supplied structured fields; `undefined` entries are dropped. */
export type DiagnosticFieldMap = Readonly<
	Record<string, DiagnosticFieldValue | undefined>
>;

/** Correlation IDs identifying the session, run and request that produced an event. */
export interface DiagnosticCorrelation {
	readonly SessionID?: string;

	readonly RunID?: string;

	readonly RequestID?: string;
}

/** Typed body of one normalized diagnostic event Container row. */
export interface DiagnosticRecordBody {
	readonly TimestampMillis: number;

	readonly Severity: DiagnosticSeverity;

	readonly Code: DiagnosticEventCode;

	readonly Message: string;

	readonly Fields: Readonly<Record<string, DiagnosticFieldValue>>;

	readonly SessionID?: string;

	readonly RunID?: string;

	readonly RequestID?: string;
}

/** Kind schema of one diagnostic event Container row. */
export interface DiagnosticRecordKind extends Kind {
	readonly Body: DiagnosticRecordBody;
	readonly Name: "DiagnosticRecord";
	readonly Facets: NoFacets;
}

/** One normalized diagnostic event Container row. */
export type DiagnosticRecord = Container<DiagnosticRecordKind>;

/** Output sink receiving every normalized diagnostic record. */
export type DiagnosticSink = (Record: DiagnosticRecord) => void;

/** Typed body of the defensive diagnostic snapshot Container row. */
export interface DiagnosticSnapshotBody {
	readonly Total: number;

	readonly Dropped: number;

	readonly Distinct: number;

	readonly Counters: Readonly<Record<string, number>>;

	readonly Recent: readonly DiagnosticRecord[];
}

/** Kind schema of the diagnostic snapshot Container row. */
export interface DiagnosticSnapshotKind extends Kind {
	readonly Body: DiagnosticSnapshotBody;
	readonly Name: "DiagnosticSnapshot";
	readonly Facets: NoFacets;
}

/** Defensive snapshot returned by `ReadDiagnostic` as a Container row. */
export type DiagnosticSnapshot = Container<DiagnosticSnapshotKind>;

/** Maximum distinct event codes tracked in `Counters`. */
export const MaximumDiagnosticCode = 64;

/** Maximum recent events retained for `ReadDiagnostic().Recent`. */
export const MaximumDiagnosticRecent = 64;

/** Maximum characters retained from one message. */
export const MaximumDiagnosticMessage = 512;

/** Maximum structured fields retained on one record. */
export const MaximumDiagnosticField = 16;

/** Maximum characters retained from one field value or key. */
export const MaximumDiagnosticFieldText = 256;

/** Maximum characters retained from one correlation identifier. */
export const MaximumDiagnosticIdentifier = 128;

const ForbiddenFieldKeys = new Set(["__proto__", "constructor", "prototype"]);

const BoundText = (Value: unknown, Maximum: number): string => {
	const Text = typeof Value === "string" ? Value : "";

	return Text.length > Maximum ? Text.slice(0, Maximum) : Text;
};

const NormalizeFields = (
	Fields: DiagnosticFieldMap | undefined,
): Readonly<Record<string, DiagnosticFieldValue>> => {
	const Normalized: Record<string, DiagnosticFieldValue> = {};

	if (Fields === undefined || Fields === null || typeof Fields !== "object") {
		return Normalized;
	}

	const Keys = Object.keys(Fields).sort();

	let Count = 0;

	for (const RawKey of Keys) {
		if (Count >= MaximumDiagnosticField) break;

		const Key = BoundText(RawKey, MaximumDiagnosticFieldText);

		if (Key.length === 0 || ForbiddenFieldKeys.has(Key)) continue;

		const Value = Fields[RawKey];

		if (Value === undefined) continue;

		if (typeof Value === "string") {
			Normalized[Key] = BoundText(Value, MaximumDiagnosticFieldText);

			Count += 1;
		} else if (typeof Value === "number") {
			if (!Number.isFinite(Value)) continue;

			Normalized[Key] = Value;

			Count += 1;
		} else if (typeof Value === "boolean") {
			Normalized[Key] = Value;

			Count += 1;
		}
	}

	return Normalized;
};

const NormalizeIdentifier = (Value: unknown): string | undefined => {
	if (typeof Value !== "string") return undefined;

	const Bounded = BoundText(Value, MaximumDiagnosticIdentifier);

	return Bounded.length > 0 ? Bounded : undefined;
};

const NormalizeCorrelation = (
	Ambient: DiagnosticCorrelation,

	Explicit: DiagnosticCorrelation | undefined,
): DiagnosticCorrelation => {
	const SessionID =
		NormalizeIdentifier(Explicit?.SessionID) ??
		NormalizeIdentifier(Ambient.SessionID);

	const RunID =
		NormalizeIdentifier(Explicit?.RunID) ??
		NormalizeIdentifier(Ambient.RunID);

	const RequestID =
		NormalizeIdentifier(Explicit?.RequestID) ??
		NormalizeIdentifier(Ambient.RequestID);

	return {
		...(SessionID === undefined ? {} : { SessionID }),
		...(RunID === undefined ? {} : { RunID }),
		...(RequestID === undefined ? {} : { RequestID }),
	};
};

/** Canonical wire shape emitted by `RenderDiagnosticJSON`. */
interface DiagnosticJSONPayload {
	timestampMillis: number;

	severity: DiagnosticSeverity;

	code: DiagnosticEventCode;

	message: string;

	sessionID?: string;

	runID?: string;

	requestID?: string;

	fields: Record<string, DiagnosticFieldValue>;
}

/** Render one record as a single-line canonical JSON object. */
export const RenderDiagnosticJSON = (Record: DiagnosticRecord): string => {
	const Body = Record.Body;

	const Fields: Record<string, DiagnosticFieldValue> = {};

	for (const Key of Object.keys(Body.Fields).sort()) {
		Fields[Key] = Body.Fields[Key] as DiagnosticFieldValue;
	}

	return JSON.stringify({
		timestampMillis: Body.TimestampMillis,

		severity: Body.Severity,

		code: Body.Code,

		message: Body.Message,
		...(Body.SessionID === undefined
			? {}
			: { sessionID: Body.SessionID }),
		...(Body.RunID === undefined ? {} : { runID: Body.RunID }),
		...(Body.RequestID === undefined
			? {}
			: { requestID: Body.RequestID }),

		fields: Fields,
	} satisfies DiagnosticJSONPayload);
};

/** Render one record as a human-readable `[SEVERITY] code "message" ...` line. */
export const RenderDiagnosticText = (Record: DiagnosticRecord): string => {
	const Body = Record.Body;

	const Parts: string[] = [
		`[${Body.Severity.toUpperCase()}]`,

		Body.Code,

		JSON.stringify(Body.Message),
	];

	if (Body.SessionID !== undefined) {
		Parts.push(`sessionID=${JSON.stringify(Body.SessionID)}`);
	}

	if (Body.RunID !== undefined) {
		Parts.push(`runID=${JSON.stringify(Body.RunID)}`);
	}

	if (Body.RequestID !== undefined) {
		Parts.push(`requestID=${JSON.stringify(Body.RequestID)}`);
	}

	for (const Key of Object.keys(Body.Fields).sort()) {
		Parts.push(`${Key}=${JSON.stringify(Body.Fields[Key])}`);
	}

	return Parts.join(" ");
};

const DefaultSink: DiagnosticSink = (Record) => {
	try {
		const Line = RenderDiagnosticText(Record);

		if (Record.Body.Severity === "error" || Record.Body.Severity === "warn") {
			console.warn(Line);
		} else if (Record.Body.Severity === "info") {
			console.info(Line);
		} else {
			console.debug(Line);
		}
	} catch {
		// swallow-policy: justified - the default console sink is best-effort; a missing console must not break the caller.
	}
};

const Store: {
	Total: number;

	Dropped: number;

	Counters: Map<string, number>;

	Recent: DiagnosticRecord[];

	Correlation: DiagnosticCorrelation;

	Sink: DiagnosticSink;

	Clock: Clock;
} = {
	Clock: SystemClock,

	Correlation: {},

	Counters: new Map<string, number>(),

	Dropped: 0,

	Recent: [],

	Sink: DefaultSink,

	Total: 0,
};

/** Record one structured diagnostic event; never throws. */
const RecordDiagnostic = (
	Code: DiagnosticEventCode,

	Message: string,

	Fields?: DiagnosticFieldMap,

	Correlation?: DiagnosticCorrelation,
): DiagnosticRecord => {
	const Severity: DiagnosticSeverity =
		(
			DiagnosticEventSeverity as Readonly<
				Record<string, DiagnosticSeverity>
			>
		)[Code] ?? "info";

	const Merged = NormalizeCorrelation(Store.Correlation, Correlation);

	const Record: DiagnosticRecord = CreateContainer<DiagnosticRecordKind>(
		`Diagnostic:${Code}:${Store.Total + 1}`,
		{
			TimestampMillis: Store.Clock.WallMillis(),

			Severity,

			Code,

			Message: BoundText(Message, MaximumDiagnosticMessage),

			Fields: NormalizeFields(Fields),
			...(Merged.SessionID === undefined
				? {}
				: { SessionID: Merged.SessionID }),
			...(Merged.RunID === undefined ? {} : { RunID: Merged.RunID }),
			...(Merged.RequestID === undefined
				? {}
				: { RequestID: Merged.RequestID }),
		},
	);

	Store.Total += 1;

	const Existing = Store.Counters.get(Code);

	if (Existing !== undefined) {
		Store.Counters.set(Code, Existing + 1);
	} else if (Store.Counters.size < MaximumDiagnosticCode) {
		Store.Counters.set(Code, 1);
	} else {
		Store.Dropped += 1;
	}

	Store.Recent.push(Record);

	if (Store.Recent.length > MaximumDiagnosticRecent) {
		Store.Recent.splice(0, Store.Recent.length - MaximumDiagnosticRecent);
	}

	try {
		Store.Sink(Record);
	} catch {
		// swallow-policy: justified - a failing sink must not turn a diagnostic into a caller failure.
	}

	return Record;
};

export default RecordDiagnostic;

/** Record one structured diagnostic event using the code's generated default message template. */
export const RecordDiagnosticDefault = (
	Code: DiagnosticEventCode,

	Fields?: DiagnosticFieldMap,

	Correlation?: DiagnosticCorrelation,
): DiagnosticRecord => {
	const Values: Record<string, string | number | boolean> = {};

	for (const Key of Object.keys(Fields ?? {}).sort()) {
		const Value = Fields?.[Key];

		if (
			Value !== undefined &&
			(typeof Value === "string" ||
				(typeof Value === "number" && Number.isFinite(Value)) ||
				typeof Value === "boolean")
		) {
			Values[Key] = Value;
		}
	}

	return RecordDiagnostic(
		Code,

		RenderDiagnosticMessage(Code, Values),

		Fields,

		Correlation,
	);
};

/** Run `Action` with the ambient correlation extended by `Correlation`. */
export const WithDiagnosticCorrelation = <Result>(
	Correlation: DiagnosticCorrelation,

	Action: () => Result,
): Result => {
	const Previous = Store.Correlation;

	Store.Correlation = NormalizeCorrelation(Previous, Correlation);

	try {
		return Action();
	} finally {
		Store.Correlation = Previous;
	}
};

/** Read a defensive snapshot of the bounded recorder, optionally filtered to one code. */
export const ReadDiagnostic = (
	Code?: DiagnosticEventCode,
): DiagnosticSnapshot => {
	const Counters: Record<string, number> = {};

	for (const [EntryCode, Count] of Store.Counters) {
		if (Code !== undefined && EntryCode !== Code) continue;

		Counters[EntryCode] = Count;
	}

	const Recent =
		Code === undefined
			? Store.Recent.map((Record) => ({ ...Record }))
			: Store.Recent.filter((Record) => Record.Body.Code === Code).map(
					(Record) => ({ ...Record }),
				);

	return CreateContainer<DiagnosticSnapshotKind>("DiagnosticSnapshot", {
		Counters,

		Distinct: Store.Counters.size,

		Dropped: Store.Dropped,

		Recent,

		Total: Store.Total,
	});
};

/** Clear every counter, recent event and the ambient correlation; the sink and clock stay configured. */
export const ResetDiagnostic = (): void => {
	Store.Total = 0;

	Store.Dropped = 0;

	Store.Counters.clear();

	Store.Recent.length = 0;

	Store.Correlation = {};
};

/** Replace the output sink; `undefined` restores the default human-readable console sink. */
export const SetDiagnosticSink = (Sink?: DiagnosticSink): void => {
	Store.Sink = Sink ?? DefaultSink;
};

/** Replace the timestamp clock; `undefined` restores the process `SystemClock`. */
export const SetDiagnosticClock = (Clock?: Clock): void => {
	Store.Clock = Clock ?? SystemClock;
};

