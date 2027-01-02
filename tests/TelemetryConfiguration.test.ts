/**
 * # Common/tests/TelemetryConfiguration.test.ts: shared telemetry keys, endpoint fallback and per-host policy parsing
 *
 * @module Common/tests/TelemetryConfiguration
 *
 * ## Contract
 *
 * - Owns the shared key names and local default endpoint.
 * - Exercises the three host policy presets with their exact default, boolean spelling, Pipe fallback and production semantics.
 * - `MUST` fail on any violation; no silent skip.
 */

import { describe, expect, it } from "vitest";

import {
	CaptureKey,
	DefaultPipe,
	EmitKey,
	EnabledByDefaultPolicy,
	NodeEnvironmentKey,
	OpenTelemetryEndpointKey,
	PipeKey,
	ProductionAwarePolicy,
	ResolveTelemetryConfiguration,
	StrictOptInPolicy,
} from "../TypeScript/Function/TelemetryConfiguration.js";

describe("TelemetryConfiguration", () => {
	it("owns the shared telemetry keys and local default endpoint", () => {
		expect(DefaultPipe).toBe("http://127.0.0.1:4318");

		expect(CaptureKey).toBe("Capture");

		expect(EmitKey).toBe("Emit");

		expect(PipeKey).toBe("Pipe");

		expect(NodeEnvironmentKey).toBe("NODE_ENV");

		expect(OpenTelemetryEndpointKey).toBe("OTEL_EXPORTER_OTLP_ENDPOINT");
	});

	it("EnabledByDefaultPolicy enables by default and disables only on literal false", () => {
		expect(ResolveTelemetryConfiguration({}, EnabledByDefaultPolicy)).toEqual({
			Capture: true,

			Emit: true,

			Pipe: DefaultPipe,
		});

		expect(
			ResolveTelemetryConfiguration({ Capture: "false" }, EnabledByDefaultPolicy),
		).toEqual({ Capture: false, Emit: false, Pipe: DefaultPipe });

		expect(
			ResolveTelemetryConfiguration({ Emit: "false" }, EnabledByDefaultPolicy),
		).toEqual({ Capture: true, Emit: false, Pipe: DefaultPipe });

		expect(
			ResolveTelemetryConfiguration(
				{ Capture: "FALSE", Emit: "0", Pipe: "" },

				EnabledByDefaultPolicy,
			),
		).toEqual({ Capture: true, Emit: true, Pipe: "" });

		expect(
			ResolveTelemetryConfiguration(
				{ Pipe: "http://127.0.0.1:9999/" },

				EnabledByDefaultPolicy,
			).Pipe,
		).toBe("http://127.0.0.1:9999/");
	});

	it("ProductionAwarePolicy uses false words, empty Pipe fallback and production disable", () => {
		expect(ResolveTelemetryConfiguration({}, ProductionAwarePolicy)).toEqual({
			Capture: true,

			Emit: true,

			Pipe: DefaultPipe,
		});

		for (const Value of ["false", "0", "off", "", " FALSE ", "Off"]) {
			expect(
				ResolveTelemetryConfiguration({ Emit: Value }, ProductionAwarePolicy)
					.Emit,
			).toBe(false);
		}

		expect(
			ResolveTelemetryConfiguration({ Emit: "no" }, ProductionAwarePolicy).Emit,
		).toBe(true);

		expect(
			ResolveTelemetryConfiguration({ Capture: "off" }, ProductionAwarePolicy)
				.Emit,
		).toBe(false);

		expect(
			ResolveTelemetryConfiguration({ Pipe: "  " }, ProductionAwarePolicy).Pipe,
		).toBe("  ");

		expect(
			ResolveTelemetryConfiguration({ Pipe: "" }, ProductionAwarePolicy).Pipe,
		).toBe(DefaultPipe);

		expect(
			ResolveTelemetryConfiguration({}, ProductionAwarePolicy, true).Emit,
		).toBe(false);

		expect(
			ResolveTelemetryConfiguration(
				{ Pipe: "http://127.0.0.1:9999" },

				ProductionAwarePolicy,

				true,
			),
		).toEqual({
			Capture: true,

			Emit: false,

			Pipe: "http://127.0.0.1:9999",
		});
	});

	it("StrictOptInPolicy requires literal true and preserves empty Pipe", () => {
		expect(ResolveTelemetryConfiguration({}, StrictOptInPolicy)).toEqual({
			Capture: false,

			Emit: false,

			Pipe: DefaultPipe,
		});

		expect(
			ResolveTelemetryConfiguration(
				{ Capture: "true", Emit: "true", Pipe: "" },

				StrictOptInPolicy,
			),
		).toEqual({ Capture: true, Emit: true, Pipe: "" });

		expect(
			ResolveTelemetryConfiguration({ Capture: "true" }, StrictOptInPolicy).Emit,
		).toBe(false);

		expect(
			ResolveTelemetryConfiguration(
				{ Capture: "TRUE", Emit: "1" },

				StrictOptInPolicy,
			),
		).toEqual({ Capture: false, Emit: false, Pipe: DefaultPipe });

		expect(
			ResolveTelemetryConfiguration(
				{ Capture: "true", Emit: "true" },

				StrictOptInPolicy,

				true,
			).Emit,
		).toBe(true);
	});
});
