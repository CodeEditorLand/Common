/**
 * # Common/tests/RecordDiagnostic.test.ts: structured diagnostic primitive contract tests.
 *
 * @module Common/tests/RecordDiagnostic.test
 *
 * ## Contract
 *
 * - `RecordDiagnostic` applies the registry severity, bounds message and field text, sorts fields and forwards the record to the configured sink.
 * - `RenderDiagnosticJSON` emits one canonical JSON line carrying timestamp, severity, code, message, correlation IDs and sorted fields; `RenderDiagnosticText` renders the human-readable form.
 * - `WithDiagnosticCorrelation` propagates session/run/request IDs through nested calls, lets explicit IDs override, and restores the previous correlation after return or throw.
 * - Distinct counters stop at `MaximumDiagnosticCode` while `Dropped` increments; `Recent` stays bounded at `MaximumDiagnosticRecent`.
 * - A throwing sink never escapes `RecordDiagnostic`; `ReadDiagnostic(Code)` filters counters and recent events.
 * - The TypeScript registry is identical to the authored Rust rows in `Substrate/Hosted/Source/Diagnostic.rs` (code, alias, severity and summary).
 *
 * ## Limits
 *
 * - Uses the real process clock; asserts timestamp presence and ordering, not wall-clock values.
 * - Does not test cross-module-instance sharing (each loaded copy owns its own recorder).
 */

import { readFileSync } from "node:fs";

import { dirname, resolve } from "node:path";

import { fileURLToPath } from "node:url";

import { beforeEach, describe, expect, it } from "vitest";

import RecordDiagnostic, {
	DiagnosticEvent,
	DiagnosticEventRegistry,
	MaximumDiagnosticCode,
	MaximumDiagnosticField,
	MaximumDiagnosticFieldText,
	MaximumDiagnosticMessage,
	MaximumDiagnosticRecent,
	ReadDiagnostic,
	RenderDiagnosticJSON,
	RenderDiagnosticText,
	ResetDiagnostic,
	SetDiagnosticSink,
	WithDiagnosticCorrelation,
} from "../TypeScript/Function/RecordDiagnostic.js";

const LandRoot = resolve(dirname(fileURLToPath(import.meta.url)), "../../..");

const RustDiagnosticSource = readFileSync(
	resolve(LandRoot, "Substrate/Hosted/Source/Diagnostic.rs"),

	"utf8",
);

describe("RecordDiagnostic", () => {
	beforeEach(() => {
		ResetDiagnostic();

		SetDiagnosticSink(undefined);
	});

	it("registers stable codes with default severities", () => {
		expect(
			DiagnosticEventRegistry[
				DiagnosticEvent.BridgeDiagnosticDeliveryFailed
			],
		).toMatchObject({
			Severity: "warn",
		});

		expect(
			DiagnosticEventRegistry[DiagnosticEvent.BridgeHandlerFailed],
		).toMatchObject({
			Severity: "error",
		});

		expect(
			DiagnosticEventRegistry[DiagnosticEvent.MistMalformedReply],
		).toMatchObject({
			Severity: "warn",
		});

		expect(
			DiagnosticEventRegistry[
				DiagnosticEvent.MistMalformedReplySuppressed
			],
		).toMatchObject({
			Severity: "info",
		});

		expect(
			DiagnosticEventRegistry[
				DiagnosticEvent.ProgressResolveServiceFailed
			],
		).toEqual({
			Severity: "warn",
			Summary:
				"Sky progress could not read the workbench Progress service",
		});

		expect(
			DiagnosticEventRegistry[DiagnosticEvent.ProgressWithProgressFailed],
		).toEqual({
			Severity: "error",
			Summary: "Sky progress withProgress threw or rejected",
		});

		expect(
			DiagnosticEventRegistry[
				DiagnosticEvent.ProgressReportPendingFailed
			],
		).toEqual({
			Severity: "warn",
			Summary: "Sky progress could not replay a pending progress update",
		});

		expect(
			DiagnosticEventRegistry[DiagnosticEvent.ProgressReportUpdateFailed],
		).toEqual({
			Severity: "warn",
			Summary: "Sky progress could not report a progress update",
		});

		expect(
			DiagnosticEventRegistry[DiagnosticEvent.ProgressNotifyCancelFailed],
		).toEqual({
			Severity: "warn",
			Summary:
				"Sky progress could not deliver the cancellation notification",
		});

		expect(
			DiagnosticEventRegistry[DiagnosticEvent.SCMRegisterFailed],
		).toEqual({
			Severity: "error",
			Summary:
				"Sky SCM provider registration was rejected; CustomEvent fallback kept",
		});

		expect(
			DiagnosticEventRegistry[DiagnosticEvent.SCMEmitterFailed],
		).toEqual({
			Severity: "warn",
			Summary: "Sky SCM shim emitter fire failed",
		});

		expect(
			DiagnosticEventRegistry[DiagnosticEvent.BridgeServiceCallFailed],
		).toEqual({
			Severity: "warn",
			Summary:
				"A Sky bridge installer could not complete a workbench service call",
		});

		expect(
			DiagnosticEventRegistry[DiagnosticEvent.WindCancelFailed],
		).toEqual({
			Severity: "warn",
			Summary:
				"Wind could not deliver a Cancel envelope for a rejected request",
		});

		expect(
			DiagnosticEventRegistry[DiagnosticEvent.MountainSkyEmitDelivered],
		).toEqual({
			Severity: "debug",
			Summary: "Mountain delivered a renderer event on a sky:// channel",
		});

		expect(
			DiagnosticEventRegistry[
				DiagnosticEvent.MountainCommandTreeViewRevealFailed
			],
		).toEqual({
			Severity: "error",
			Summary: "The native RevealTreeViewItem command failed",
		});
	});

	it("matches the authored Rust diagnostic rows exactly", () => {
		const SeverityWords: Record<string, string> = {
			Debug: "debug",
			Error: "error",
			Info: "info",
			Warn: "warn",
		};

		const RustRows = [
			...RustDiagnosticSource.matchAll(
				/^\t([A-Za-z0-9_]+) => "([^"]+)", (Debug|Info|Warn|Error), "([^"]*)";$/gm,
			),
		].map((Match) => ({
			Code: Match[2] as string,
			Severity: SeverityWords[Match[3] as string],
			Summary: Match[4] as string,
			Variant: Match[1] as string,
		}));

		expect(RustRows).toHaveLength(53);

		expect(Object.keys(DiagnosticEventRegistry).sort()).toEqual(
			RustRows.map((Row) => Row.Code).sort(),
		);

		expect(Object.keys(DiagnosticEvent).sort()).toEqual(
			RustRows.map((Row) => Row.Variant).sort(),
		);

		for (const Row of RustRows) {
			expect(
				DiagnosticEventRegistry[
					Row.Code as keyof typeof DiagnosticEventRegistry
				],
			).toEqual({
				Severity: Row.Severity,
				Summary: Row.Summary,
			});

			expect(
				DiagnosticEvent[Row.Variant as keyof typeof DiagnosticEvent],
			).toBe(Row.Code);
		}
	});

	it("normalizes severity, message and fields, and forwards to the sink", () => {
		const Seen: unknown[] = [];

		SetDiagnosticSink((Record) => Seen.push(Record));

		const Record = RecordDiagnostic(
			DiagnosticEvent.MistMalformedReply,

			"x".repeat(MaximumDiagnosticMessage + 40),

			{
				zeta: "z".repeat(MaximumDiagnosticFieldText + 10),
				alpha: 3,
				flag: true,
				missing: undefined,
				notFinite: Number.NaN,
				ignored: { nested: true } as unknown as string,
				["__proto__"]: "forbidden",
			},
		);

		expect(Record.Severity).toBe("warn");

		expect(Record.Message).toHaveLength(MaximumDiagnosticMessage);

		expect(Record.Fields).toEqual({
			alpha: 3,
			flag: true,
			zeta: "z".repeat(MaximumDiagnosticFieldText),
		});

		expect(Object.keys(Record.Fields)).toEqual(["alpha", "flag", "zeta"]);

		expect(Seen).toHaveLength(1);

		expect(Seen[0]).toBe(Record);
	});

	it("bounds the number of retained fields", () => {
		const Fields: Record<string, string> = {};

		for (let Index = 0; Index < MaximumDiagnosticField + 5; Index += 1) {
			Fields[`key-${String(Index).padStart(2, "0")}`] = String(Index);
		}

		const Record = RecordDiagnostic(
			DiagnosticEvent.MistMalformedReply,

			"bounded fields",

			Fields,
		);

		expect(Object.keys(Record.Fields)).toHaveLength(MaximumDiagnosticField);

		expect(Object.keys(Record.Fields)[0]).toBe("key-00");
	});

	it("renders canonical JSON and human-readable text", () => {
		const Record = RecordDiagnostic(
			DiagnosticEvent.MistRequestTimeout,

			'RPC timed out "quoted"',

			{ id: 7, method: "getThing" },

			{ RequestID: "request-3", RunID: "run-2", SessionID: "session-1" },
		);

		const JSONLine = RenderDiagnosticJSON(Record);

		expect(JSONLine).not.toContain("\n");

		const Parsed = JSON.parse(JSONLine) as Record<string, unknown>;

		expect(Object.keys(Parsed)).toEqual([
			"timestampMillis",

			"severity",

			"code",

			"message",

			"sessionID",

			"runID",

			"requestID",

			"fields",
		]);

		expect(Parsed).toMatchObject({
			code: "wind.mist.request-timeout",
			fields: { id: 7, method: "getThing" },
			message: 'RPC timed out "quoted"',
			requestID: "request-3",
			runID: "run-2",
			sessionID: "session-1",
			severity: "warn",
		});

		expect(Parsed.timestampMillis).toBe(Record.TimestampMillis);

		const Text = RenderDiagnosticText(Record);

		expect(Text).toBe(
			'[WARN] wind.mist.request-timeout "RPC timed out \\"quoted\\"" sessionID="session-1" runID="run-2" requestID="request-3" id=7 method="getThing"',
		);
	});

	it("omits absent correlation IDs from JSON and text", () => {
		const Record = RecordDiagnostic(
			DiagnosticEvent.BridgeDiagnosticDeliveryFailed,

			"delivery failed",
		);

		const Parsed = JSON.parse(RenderDiagnosticJSON(Record)) as Record<
			string,
			unknown
		>;

		expect(Object.keys(Parsed)).toEqual([
			"timestampMillis",

			"severity",

			"code",

			"message",

			"fields",
		]);

		expect(RenderDiagnosticText(Record)).toBe(
			'[WARN] sky.bridge.diagnostic-delivery-failed "delivery failed"',
		);
	});

	it("propagates ambient correlation through nested calls and explicit overrides", () => {
		const Captured: Array<Record<string, unknown>> = [];

		SetDiagnosticSink((Record) => Captured.push(Record));

		WithDiagnosticCorrelation(
			{ RunID: "run-1", SessionID: "session-1" },

			() => {
				RecordDiagnostic(
					DiagnosticEvent.MistInvokeDisconnected,

					"outer",

					{
						method: "a",
					},
				);

				WithDiagnosticCorrelation({ RequestID: "request-9" }, () => {
					RecordDiagnostic(
						DiagnosticEvent.MistRequestTimeout,

						"inner",

						{
							method: "b",
						},
					);

					RecordDiagnostic(
						DiagnosticEvent.MistMalformedReply,

						"explicit",

						{ method: "c" },

						{ SessionID: "session-override" },
					);
				});

				RecordDiagnostic(DiagnosticEvent.MistRequestTimeout, "after", {
					method: "d",
				});
			},
		);

		expect(Captured[0]).toMatchObject({
			RunID: "run-1",
			SessionID: "session-1",
		});

		expect(Captured[0]).not.toHaveProperty("RequestID");

		expect(Captured[1]).toMatchObject({
			RequestID: "request-9",
			RunID: "run-1",
			SessionID: "session-1",
		});

		expect(Captured[2]).toMatchObject({
			RequestID: "request-9",
			RunID: "run-1",
			SessionID: "session-override",
		});

		expect(Captured[3]).toMatchObject({
			RunID: "run-1",
			SessionID: "session-1",
		});

		expect(Captured[3]).not.toHaveProperty("RequestID");
	});

	it("restores ambient correlation after a throw", () => {
		expect(() =>
			WithDiagnosticCorrelation({ SessionID: "session-1" }, () => {
				throw new Error("boom");
			}),
		).toThrow("boom");

		const Record = RecordDiagnostic(
			DiagnosticEvent.MistInvokeDisconnected,

			"after throw",
		);

		expect(Record).not.toHaveProperty("SessionID");
	});

	it("bounds distinct counters and recent events", () => {
		const Codes = Object.keys(DiagnosticEventRegistry);

		SetDiagnosticSink(() => {});

		for (let Index = 0; Index < MaximumDiagnosticCode; Index += 1) {
			RecordDiagnostic(
				Codes[Index % Codes.length] as Parameters<
					typeof RecordDiagnostic
				>[0],

				"first",
			);
		}

		// Repeat an existing code: it must still aggregate, never count as dropped.
		const Repeated = Codes[0] as Parameters<typeof RecordDiagnostic>[0];

		RecordDiagnostic(Repeated, "repeat");

		let Snapshot = ReadDiagnostic();

		expect(Snapshot.Distinct).toBeLessThanOrEqual(MaximumDiagnosticCode);

		expect(Snapshot.Dropped).toBe(0);

		// Once every registry code is present, inject unregistered codes at runtime
		// to overflow the bounded counter table.
		const Fill = MaximumDiagnosticCode - Snapshot.Distinct;

		for (let Index = 0; Index < Fill; Index += 1) {
			RecordDiagnostic(
				`test.overflow.${String(Index)}` as Parameters<
					typeof RecordDiagnostic
				>[0],

				"fill",
			);
		}

		Snapshot = ReadDiagnostic();

		expect(Snapshot.Distinct).toBe(MaximumDiagnosticCode);

		expect(Snapshot.Dropped).toBe(0);

		RecordDiagnostic(
			"test.overflow.extra" as Parameters<typeof RecordDiagnostic>[0],

			"overflow",
		);

		Snapshot = ReadDiagnostic();

		expect(Snapshot.Distinct).toBe(MaximumDiagnosticCode);

		expect(Snapshot.Dropped).toBe(1);

		expect(Snapshot.Counters[Repeated]).toBe(
			Math.ceil(MaximumDiagnosticCode / Codes.length) + 1,
		);

		expect(Snapshot.Recent.length).toBeLessThanOrEqual(
			MaximumDiagnosticRecent,
		);

		expect(Snapshot.Total).toBe(MaximumDiagnosticCode + 1 + Fill + 1);
	});

	it("never throws when the sink throws and filters snapshots by code", () => {
		SetDiagnosticSink(() => {
			throw new Error("sink exploded");
		});

		expect(() =>
			RecordDiagnostic(DiagnosticEvent.BridgeReplayEventsFailed, "first"),
		).not.toThrow();

		RecordDiagnostic(DiagnosticEvent.BridgeReplayEventsFailed, "second");

		RecordDiagnostic(DiagnosticEvent.MistRequestTimeout, "other");

		const Filtered = ReadDiagnostic(
			DiagnosticEvent.BridgeReplayEventsFailed,
		);

		expect(Filtered.Counters).toEqual({
			"sky.bridge.replay-events-failed": 2,
		});

		expect(Filtered.Recent.map((Record) => Record.Message)).toEqual([
			"first",

			"second",
		]);

		expect(Filtered.Total).toBe(3);

		expect(Filtered.Distinct).toBe(2);
	});

	it("returns defensive copies that callers cannot mutate into the store", () => {
		SetDiagnosticSink(() => {});

		RecordDiagnostic(DiagnosticEvent.BridgeHandlerFailed, "handler threw", {
			Channel: "sky://a",
		});

		const First = ReadDiagnostic().Recent[0] as { Message: string };

		First.Message = "tampered";

		expect(ReadDiagnostic().Recent[0]?.Message).toBe("handler threw");
	});
});
