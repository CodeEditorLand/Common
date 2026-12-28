/**
 * # Common/TypeScript/Function/RecordDiagnostic.ts: structured diagnostic events with stable codes, correlation and bounded counters.
 *
 * @module Function/RecordDiagnostic
 *
 * ## Contract
 *
 * - `DiagnosticEventRegistry` is the stable registry of event codes; each entry
 *   carries a default `Severity` (`debug`, `info`, `warn`, `error`) and a
 *   one-line `Summary`. `DiagnosticEvent` names the same codes for call sites.
 * - `RecordDiagnostic(<Code>, <Message>[, <Fields>[, <Correlation>]]) -> DiagnosticRecord`:
 *   normalizes one event (bounded message, bounded primitive fields, severity
 *   from the registry), merges the ambient correlation with the explicit one,
 *   updates bounded process-local counters and recent events, and forwards the
 *   record to the configured sink. It MUST NOT throw.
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
 *
 * ## Limits
 *
 * - Process-local only; no persistence, timers, stack capture or transport.
 * - At most `MaximumDiagnosticCode` distinct codes and `MaximumDiagnosticRecent`
 *   recent events are retained; overflow increments `Dropped` while existing
 *   codes still aggregate. The sink still receives every event.
 * - Correlation is ambient module state: interleaved asynchronous scopes that
 *   must not share correlation pass it explicitly to `RecordDiagnostic`.
 * - Field values are strings, finite numbers or booleans; other values are
 *   dropped. Keys are sorted in both renderers for deterministic output.
 */

/** Severity levels in increasing order of importance. */
export type DiagnosticSeverity = "debug" | "info" | "warn" | "error";

/** One stable event definition: default severity and one-line summary. */
export interface DiagnosticEventDefinition {
	readonly Severity: DiagnosticSeverity;
	readonly Summary: string;
}

/** Stable registry of structured diagnostic event codes shared across Elements. */
export const DiagnosticEventRegistry = {
	"sky.bridge.diagnostic-delivery-failed": {
		Severity: "warn",
		Summary: "SkyBridge could not deliver a diagnostic line to Mountain",
	},
	"sky.bridge.handler-failed": {
		Severity: "error",
		Summary: "A SkyBridge channel handler threw",
	},
	"sky.bridge.listener-register-failed": {
		Severity: "error",
		Summary: "A SkyBridge channel listener could not be registered",
	},
	"sky.bridge.replay-events-failed": {
		Severity: "warn",
		Summary: "SkyBridge replay-events invocation failed",
	},
	"sky.progress.resolve-service": {
		Severity: "warn",
		Summary: "Sky progress could not read the workbench Progress service",
	},
	"sky.progress.with-progress": {
		Severity: "error",
		Summary: "Sky progress withProgress threw or rejected",
	},
	"sky.progress.report-pending": {
		Severity: "warn",
		Summary: "Sky progress could not replay a pending progress update",
	},
	"sky.progress.report-update": {
		Severity: "warn",
		Summary: "Sky progress could not report a progress update",
	},
	"sky.progress.notify-cancel": {
		Severity: "warn",
		Summary: "Sky progress could not deliver the cancellation notification",
	},
	"wind.mist.malformed-reply": {
		Severity: "warn",
		Summary: "MistWebSocketTransport dropped a malformed reply",
	},
	"wind.mist.malformed-reply-suppressed": {
		Severity: "info",
		Summary: "MistWebSocketTransport suppressed repeated malformed-reply warnings",
	},
	"wind.mist.invoke-disconnected": {
		Severity: "warn",
		Summary: "MistWebSocketTransport refused an RPC while disconnected",
	},
	"wind.mist.request-timeout": {
		Severity: "warn",
		Summary: "MistWebSocketTransport timed out waiting for a reply",
	},
	"cocoon.bridge.request-failed": {
		Severity: "error",
		Summary: "Cocoon could not complete a bridged request",
	},
	"mountain.ipc.dispatch-failed": {
		Severity: "error",
		Summary: "Mountain IPC dispatch failed",
	},
	"mountain.lifecycle.startup-failed": {
		Severity: "error",
		Summary: "Mountain runtime startup failed",
	},
	"mountain.lifecycle.shutdown-failed": {
		Severity: "error",
		Summary: "Mountain runtime shutdown failed",
	},
} as const satisfies Readonly<Record<string, DiagnosticEventDefinition>>;

/** Stable event code. */
export type DiagnosticEventCode = keyof typeof DiagnosticEventRegistry;

/** Ergonomic names for the stable event codes. */
export const DiagnosticEvent = {
	BridgeDiagnosticDeliveryFailed: "sky.bridge.diagnostic-delivery-failed",
	BridgeHandlerFailed: "sky.bridge.handler-failed",
	BridgeListenerRegisterFailed: "sky.bridge.listener-register-failed",
	BridgeReplayEventsFailed: "sky.bridge.replay-events-failed",
	ProgressResolveServiceFailed: "sky.progress.resolve-service",
	ProgressWithProgressFailed: "sky.progress.with-progress",
	ProgressReportPendingFailed: "sky.progress.report-pending",
	ProgressReportUpdateFailed: "sky.progress.report-update",
	ProgressNotifyCancelFailed: "sky.progress.notify-cancel",
	MistMalformedReply: "wind.mist.malformed-reply",
	MistMalformedReplySuppressed: "wind.mist.malformed-reply-suppressed",
	MistInvokeDisconnected: "wind.mist.invoke-disconnected",
	MistRequestTimeout: "wind.mist.request-timeout",
	CocoonBridgeRequestFailed: "cocoon.bridge.request-failed",
	MountainIPCDispatchFailed: "mountain.ipc.dispatch-failed",
	MountainLifecycleStartupFailed: "mountain.lifecycle.startup-failed",
	MountainLifecycleShutdownFailed: "mountain.lifecycle.shutdown-failed",
} as const satisfies Readonly<Record<string, DiagnosticEventCode>>;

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

/** One normalized diagnostic event. */
export interface DiagnosticRecord {
	readonly TimestampMillis: number;
	readonly Severity: DiagnosticSeverity;
	readonly Code: DiagnosticEventCode;
	readonly Message: string;
	readonly Fields: Readonly<Record<string, DiagnosticFieldValue>>;
	readonly SessionID?: string;
	readonly RunID?: string;
	readonly RequestID?: string;
}

/** Output sink receiving every normalized diagnostic record. */
export type DiagnosticSink = (Record: DiagnosticRecord) => void;

/** Defensive snapshot returned by `ReadDiagnostic`. */
export interface DiagnosticSnapshot {
	readonly Total: number;
	readonly Dropped: number;
	readonly Distinct: number;
	readonly Counters: Readonly<Record<string, number>>;
	readonly Recent: readonly DiagnosticRecord[];
}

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
		NormalizeIdentifier(Explicit?.RunID) ?? NormalizeIdentifier(Ambient.RunID);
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
	const Fields: Record<string, DiagnosticFieldValue> = {};
	for (const Key of Object.keys(Record.Fields).sort()) {
		Fields[Key] = Record.Fields[Key] as DiagnosticFieldValue;
	}
	const Payload: DiagnosticJSONPayload = {
		timestampMillis: Record.TimestampMillis,
		severity: Record.Severity,
		code: Record.Code,
		message: Record.Message,
		...(Record.SessionID === undefined ? {} : { sessionID: Record.SessionID }),
		...(Record.RunID === undefined ? {} : { runID: Record.RunID }),
		...(Record.RequestID === undefined
			? {}
			: { requestID: Record.RequestID }),
		fields: Fields,
	};
	return JSON.stringify(Payload);
};

/** Render one record as a human-readable `[SEVERITY] code "message" ...` line. */
export const RenderDiagnosticText = (Record: DiagnosticRecord): string => {
	const Parts: string[] = [
		`[${Record.Severity.toUpperCase()}]`,
		Record.Code,
		JSON.stringify(Record.Message),
	];
	if (Record.SessionID !== undefined) {
		Parts.push(`sessionID=${JSON.stringify(Record.SessionID)}`);
	}
	if (Record.RunID !== undefined) {
		Parts.push(`runID=${JSON.stringify(Record.RunID)}`);
	}
	if (Record.RequestID !== undefined) {
		Parts.push(`requestID=${JSON.stringify(Record.RequestID)}`);
	}
	for (const Key of Object.keys(Record.Fields).sort()) {
		Parts.push(`${Key}=${JSON.stringify(Record.Fields[Key])}`);
	}
	return Parts.join(" ");
};

const DefaultSink: DiagnosticSink = (Record) => {
	try {
		const Line = RenderDiagnosticText(Record);
		if (Record.Severity === "error" || Record.Severity === "warn") {
			console.warn(Line);
		} else if (Record.Severity === "info") {
			console.info(Line);
		} else {
			console.debug(Line);
		}
	} catch {
		// swallow-policy: the default console sink is best-effort; a missing console must not break the caller.
	}
};

const Store: {
	Total: number;
	Dropped: number;
	Counters: Map<string, number>;
	Recent: DiagnosticRecord[];
	Correlation: DiagnosticCorrelation;
	Sink: DiagnosticSink;
} = {
	Total: 0,
	Dropped: 0,
	Counters: new Map<string, number>(),
	Recent: [],
	Correlation: {},
	Sink: DefaultSink,
};

/** Record one structured diagnostic event; never throws. */
const RecordDiagnostic = (
	Code: DiagnosticEventCode,
	Message: string,
	Fields?: DiagnosticFieldMap,
	Correlation?: DiagnosticCorrelation,
): DiagnosticRecord => {
	const Definition = (
		DiagnosticEventRegistry as Readonly<
			Record<string, DiagnosticEventDefinition>
		>
	)[Code];
	const Severity: DiagnosticSeverity = Definition?.Severity ?? "info";
	const Merged = NormalizeCorrelation(Store.Correlation, Correlation);
	const Record: DiagnosticRecord = {
		TimestampMillis: Date.now(),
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
	};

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
		// swallow-policy: a failing sink must not turn a diagnostic into a caller failure.
	}

	return Record;
};

export default RecordDiagnostic;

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
			: Store.Recent.filter((Record) => Record.Code === Code).map(
					(Record) => ({ ...Record }),
				);
	return {
		Total: Store.Total,
		Dropped: Store.Dropped,
		Distinct: Store.Counters.size,
		Counters,
		Recent,
	};
};

/** Clear every counter, recent event and the ambient correlation; the sink stays configured. */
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
