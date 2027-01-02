/**
 * # Common/tests/OTLP.test.ts: shared OTLP identifier, timestamp, status and payload helpers
 *
 * @module Common/tests/OTLP
 *
 * ## Contract
 *
 * - Exercises trace/span identifier minting, millisecond-to-nanosecond conversion and status construction.
 * - Pins the exact Worker/Cocoon-style payload without events and the Sky-style payload with events and an error message.
 * - `MUST` fail on any violation; no silent skip.
 */

import { describe, expect, it } from "vitest";

import {
	BuildOTLPPayload,
	NewSpanIdentifier,
	NewTraceIdentifier,
	OtlpSpanStatus,
	UnixNanoFromMilliseconds,
	UnixNanoStringFromMilliseconds,
} from "../TypeScript/Function/OTLP.js";

const RandomHex = (Bytes: number): string => "ab".repeat(Bytes);

describe("OTLP helpers", () => {
	it("mints trace and span identifiers from the caller random source", () => {
		expect(NewTraceIdentifier(RandomHex)).toBe("ab".repeat(16));

		expect(NewSpanIdentifier(RandomHex)).toBe("ab".repeat(8));

		expect(NewTraceIdentifier(RandomHex)).toMatch(/^[0-9a-f]{32}$/);

		expect(NewSpanIdentifier(RandomHex)).toMatch(/^[0-9a-f]{16}$/);
	});

	it("converts milliseconds to epoch nanoseconds truncating fractional milliseconds", () => {
		expect(UnixNanoFromMilliseconds(1.9)).toBe(1_000_000n);

		expect(UnixNanoStringFromMilliseconds(2)).toBe("2000000");

		expect(UnixNanoStringFromMilliseconds(0)).toBe("0");
	});

	it("builds status objects with optional message", () => {
		expect(OtlpSpanStatus(false)).toEqual({ code: 1 });

		expect(OtlpSpanStatus(true)).toEqual({ code: 2 });

		expect(OtlpSpanStatus(true, "")).toEqual({ code: 2, message: "" });

		expect(OtlpSpanStatus(false, "detail")).toEqual({
			code: 1,

			message: "detail",
		});
	});

	it("builds a worker/cocoon-style payload without events", () => {
		const Payload = BuildOTLPPayload({
			ResourceAttributes: [["service.name", "land-editor-worker"]],

			ScopeName: "land.worker",

			ScopeVersion: "1.0.0",

			Spans: [
				{
					Attributes: [["key", "value"]],

					EndNano: 2_000_000n,

					Name: "worker:error",

					SpanID: NewSpanIdentifier(RandomHex),

					StartNano: 1_000_000n,

					Status: OtlpSpanStatus(true),

					TraceID: NewTraceIdentifier(RandomHex),
				},
			],
		});

		expect(Payload).toEqual({
			resourceSpans: [
				{
					resource: {
						attributes: [
							{
								key: "service.name",

								value: { stringValue: "land-editor-worker" },
							},
						],
					},

					scopeSpans: [
						{
							scope: { name: "land.worker", version: "1.0.0" },

							spans: [
								{
									attributes: [
										{
											key: "key",

											value: { stringValue: "value" },
										},
									],

									endTimeUnixNano: "2000000",

									kind: 1,

									name: "worker:error",

									spanId: "ab".repeat(8),

									startTimeUnixNano: "1000000",

									status: { code: 2 },

									traceId: "ab".repeat(16),
								},
							],
						},
					],
				},
			],
		});

		const Span = Payload.resourceSpans[0]!.scopeSpans[0]!.spans[0]!;

		expect(Object.keys(Span)).toEqual([
			"attributes",

			"endTimeUnixNano",

			"kind",

			"name",

			"spanId",

			"startTimeUnixNano",

			"status",

			"traceId",
		]);
	});

	it("builds a sky-style payload with events and an error message", () => {
		const Events = [
			{
				attributes: [
					{
						key: "exception.type",
						value: { stringValue: "land:boom:error" },
					},
				],

				name: "exception",

				timeUnixNano: "3000000",
			},
		];

		const Payload = BuildOTLPPayload({
			ResourceAttributes: [["service.name", "Sky"]],

			ScopeName: "land.otel.bridge",

			ScopeVersion: "1.0.0",

			Spans: [
				{
					Attributes: [["detail", "v"]],

					EndNano: "3000000",

					Events,

					Name: "land:boom:error",

					SpanID: "ab".repeat(8),

					StartNano: "3000000",

					Status: OtlpSpanStatus(true, "boom"),

					TraceID: "ab".repeat(16),
				},
			],
		});

		const Span = Payload.resourceSpans[0]!.scopeSpans[0]!.spans[0]!;

		expect(Span).toEqual({
			attributes: [
				{ key: "detail", value: { stringValue: "v" } },
			],

			endTimeUnixNano: "3000000",

			events: Events,

			kind: 1,

			name: "land:boom:error",

			spanId: "ab".repeat(8),

			startTimeUnixNano: "3000000",

			status: { code: 2, message: "boom" },

			traceId: "ab".repeat(16),
		});

		expect(Object.keys(Span)).toEqual([
			"attributes",

			"endTimeUnixNano",

			"events",

			"kind",

			"name",

			"spanId",

			"startTimeUnixNano",

			"status",

			"traceId",
		]);
	});
});
