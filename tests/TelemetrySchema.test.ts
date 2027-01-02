/**
 * # Common/tests/TelemetrySchema.test.ts: telemetry-schema runtime validation and call-site drift tests.
 *
 * @module Common/tests/TelemetrySchema.test
 *
 * ## Contract
 *
 * - Unknown events, unknown properties, missing required properties and mistyped values are refused; tier- and command-templated events resolve against declared rows.
 * - Call-site drift (Mountain `otel_*!` literals, Sky `land:*` marks) is owned by the Rust renderer/Common build and its validators, not by a test source scan.
 *
 * ## Limits
 *
 * - Runtime behaviour over the generated schema only; no repository source read.
 */

import { describe, expect, it } from "vitest";

import {
	CreateTelemetryEvent,
	ResolveTelemetryEvent,
	TelemetryErrorName,
	TelemetryIPCSpanName,
	TelemetrySessionStartName,
	ValidateTelemetryEvent,
} from "../TypeScript/Generated/TelemetrySchema.js";


describe("generated telemetry schema", () => {
	it("rejects unknown events, unknown properties, missing required properties and mistyped values", () => {
		expect(
			ValidateTelemetryEvent("land:mist:server:start", {
				address: "127.0.0.1:9",
				port: "9",
			}),
		).toMatchObject({ Ok: true });

		expect(ValidateTelemetryEvent("land:mist:server:stop", {})).toEqual({
			Ok: false,
			Refusal: "unknown-event",
		});

		expect(
			ValidateTelemetryEvent(
				"lifecycle:config:remerge-after-extension-scan",

				{},
			),
		).toEqual({ Ok: false, Refusal: "unknown-event" });

		expect(
			ResolveTelemetryEvent(
				"lifecycle:config:remerge-after-extension-scan",
			),
		).toBeUndefined();

		expect(
			ValidateTelemetryEvent("land:mist:server:start", {
				address: "127.0.0.1:9",
				bogus: "1",
				port: "9",
			}),
		).toEqual({ Ok: false, Refusal: "unknown-property" });

		expect(
			ValidateTelemetryEvent("land:mist:server:start", {
				address: "127.0.0.1:9",
			}),
		).toEqual({ Ok: false, Refusal: "missing-property" });

		expect(
			ValidateTelemetryEvent("land:mist:server:start", {
				address: "127.0.0.1:9",
				port: "not-a-number",
			}),
		).toEqual({ Ok: false, Refusal: "invalid-property-value" });

		expect(
			ValidateTelemetryEvent("land:echo:scheduler:start", {
				worker_count: "4",
			}),
		).toMatchObject({ Ok: true });

		expect(
			ValidateTelemetryEvent("land:echo:scheduler:start", {
				worker_count: "four",
			}),
		).toEqual({ Ok: false, Refusal: "invalid-property-value" });

		expect(() => CreateTelemetryEvent("land:unknown:event")).toThrow(
			/unknown-event/,
		);
	});

	it("resolves tier-templated and command-templated events", () => {
		expect(TelemetrySessionStartName("echo")).toBe(
			"land:echo:session:start",
		);

		expect(TelemetryErrorName("mist")).toBe("land:mist:error");

		for (const Tier of [
			"mountain",

			"air",

			"echo",

			"rest",

			"grove",

			"mist",

			"sidecar",

			"common",
		]) {
			expect(
				ValidateTelemetryEvent(TelemetrySessionStartName(Tier), {
					arch: "x86_64",
					os: "windows",
					pid: "1",
				}),
			).toMatchObject({ Ok: true });

			expect(
				ValidateTelemetryEvent(TelemetryErrorName(Tier), {
					error_message: "disk",
					error_tag: "io_error",
				}),
			).toMatchObject({ Ok: true });
		}

		expect(
			ValidateTelemetryEvent("land:nope:session:start", {
				arch: "x86_64",
				os: "windows",
				pid: "1",
			}),
		).toEqual({ Ok: false, Refusal: "unknown-event" });

		expect(
			ValidateTelemetryEvent(
				TelemetryIPCSpanName("file:readFile", false),

				{ "ipc.command": "file:readFile" },
			),
		).toMatchObject({ Ok: true });

		expect(
			ValidateTelemetryEvent(
				TelemetryIPCSpanName("file:readFile", true),

				{ "ipc.command": "file:readFile" },
			),
		).toMatchObject({ Ok: true });

		expect(
			ValidateTelemetryEvent(
				TelemetryIPCSpanName("file:readFile", false),

				{},
			),
		).toEqual({ Ok: false, Refusal: "missing-property" });

		expect(
			ValidateTelemetryEvent(
				TelemetryIPCSpanName("file:readFile", false),

				{ extra: "x", "ipc.command": "file:readFile" },
			),
		).toEqual({ Ok: false, Refusal: "unknown-property" });

		expect(
			ValidateTelemetryEvent("land:mountain:ipc:", { "ipc.command": "" }),
		).toEqual({ Ok: false, Refusal: "unknown-event" });
	});

	it("validates browser mark details against declared mark properties only", () => {
		expect(
			ValidateTelemetryEvent("land:browserproxy:proxy:probe", {
				available: "true",
			}),
		).toMatchObject({ Ok: true });

		expect(
			ValidateTelemetryEvent("land:browserproxy:proxy:probe", {
				available: "maybe",
			}),
		).toEqual({ Ok: false, Refusal: "invalid-property-value" });

		expect(
			ValidateTelemetryEvent("land:bootstrap:start", {
				available: "true",
			}),
		).toEqual({ Ok: false, Refusal: "unknown-property" });
	});
});

