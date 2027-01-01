/**
 * # Common/tests/DiagnosticMessageCatalog.test.ts: generated diagnostic/error message catalog contract tests.
 *
 * @module Common/tests/DiagnosticMessageCatalog.test
 *
 * ## Contract
 *
 * - `MessageCatalog` contains one generated row per diagnostic and error code with severity, default template, field schema, NLS key and telemetry/log projections.
 * - `RenderDiagnosticMessage` and `RenderMessageCatalog` fill `{Placeholder}` names and leave unknown placeholders verbatim.
 * - `BuildErrorMessageCatalog` derives error rows from the authored `ErrorTaxonomy` table; diagnostic rows derive from the generated definitions.
 *
 * ## Limits
 *
 * - Pure data and formatter assertions; no process sink or clock is touched.
 */

import { describe, expect, it } from "vitest";

import {
	DiagnosticEvent,
	DiagnosticMessageCatalog,
	DiagnosticNLSKey,
	MessageCatalog,
	MessageCatalogCodes,
	ProjectDiagnosticLog,
	ProjectDiagnosticTelemetry,
	RenderDiagnosticMessage,
	RenderMessageCatalog,
} from "../TypeScript/Function/DiagnosticRegistry.js";
import {
	BuildErrorMessageCatalog,
	ErrorNLSKey,
	ErrorTaxonomy,
	ProjectErrorLog,
	ProjectErrorTelemetry,
	RenderDefaultErrorMessage,
	RenderMessageTemplate,
} from "../TypeScript/Function/ErrorTaxonomy.js";

describe("generated diagnostic message catalog", () => {
	it("has one row per diagnostic and error code with unique NLS keys", () => {
		const ErrorRows = BuildErrorMessageCatalog();

		expect(MessageCatalogCodes.length).toBe(
			Object.keys(DiagnosticMessageCatalog).length + ErrorRows.length,
		);

		const Keys = new Set<string>();

		for (const Code of MessageCatalogCodes) {
			const Row = MessageCatalog[Code];

			expect(Row).toBeDefined();

			expect(Row?.Body.DefaultTemplate.length).toBeGreaterThan(0);

			expect(Keys.has(Row?.Body.NLSKey ?? "")).toBe(false);

			Keys.add(Row?.Body.NLSKey ?? "");

			expect(Row?.Body.NLSKey).toBe(
				Row?.Body.Family === "diagnostic"
					? `diagnostic.${Code}`
					: `error.${Code}`,
			);
		}
	});

	it("renders default templates and preserves unknown placeholders", () => {
		expect(
			RenderDiagnosticMessage(DiagnosticEvent.MistRequestTimeout),
		).toBe("[MistWS] RPC timed out");

		expect(
			RenderDiagnosticMessage(
				DiagnosticEvent.MistMalformedReplySuppressed,

				{ Suppressed: 3 },
			),
		).toBe("[MistWS] suppressed 3 malformed reply warning(s)");

		expect(
			RenderDiagnosticMessage(
				DiagnosticEvent.BridgeHandlerFailed,

				{ FailureName: "TypeError", Source: "Notification.ts" },
			),
		).toBe(
			"A SkyBridge channel handler threw: TypeError (Notification.ts)",
		);

		expect(
			RenderMessageCatalog("common.filesystem.not-found", {
				Path: "/tmp/a",
			}),
		).toBe("Resource not found: /tmp/a");

		expect(RenderMessageCatalog("common.filesystem.not-found")).toBe(
			"Resource not found: {Path}",
		);

		expect(RenderMessageCatalog("unknown.code")).toBe("unknown.code");

		expect(
			RenderDefaultErrorMessage("common.filesystem.not-found", {
				Path: "/tmp/a",
			}),
		).toBe("Resource not found: /tmp/a");

		expect(RenderMessageTemplate("value={Value}", { Value: 7 })).toBe(
			"value=7",
		);
	});

	it("projects telemetry and structured log rows from code and severity", () => {
		expect(
			ProjectDiagnosticTelemetry(
				DiagnosticEvent.MistRequestTimeout,

				"[MistWS] RPC timed out",
			),
		).toEqual({
			error_message: "[MistWS] RPC timed out",
			error_tag: "wind.mist.request-timeout",
			event: "land:{tier}:error",
		});

		expect(
			ProjectDiagnosticTelemetry(
				DiagnosticEvent.MountainSkyEmitDelivered,

				"trace",
			),
		).toBeUndefined();

		expect(
			ProjectDiagnosticLog(DiagnosticEvent.MountainSkyEmitDeliveryFailed)
				?.Body,
		).toEqual({
			Event: "mountain.sky-emit.delivery-failed",
			Level: "warn",
			Tag: "sky-emit",
		});

		expect(DiagnosticNLSKey("wind.mist.request-timeout")).toBe(
			"diagnostic.wind.mist.request-timeout",
		);

		expect(
			ProjectErrorTelemetry(
				"common.filesystem.not-found",

				"Resource not found: /tmp/a",
			),
		).toEqual({
			error_message: "Resource not found: /tmp/a",
			error_tag: "common.filesystem.not-found",
			event: "land:{tier}:error",
		});

		expect(ProjectErrorLog("common.filesystem.not-found").Body).toEqual({
			Event: "common.filesystem.not-found",
			Level: "error",
			Tag: "common",
		});

		expect(ErrorNLSKey("common.filesystem.not-found")).toBe(
			"error.common.filesystem.not-found",
		);
	});

	it("derives error field schema from template placeholders", () => {
		const Row = BuildErrorMessageCatalog().find(
			(Entry) => Entry.Body.Code === "common.filesystem.io",
		);

		expect(Row?.Body.Fields.map((Field) => Field.Body.Name)).toEqual([
			"Path",

			"Description",
		]);

		expect(
			Row?.Body.Fields.every(
				(Field) => Field.Body.Kind === "string" && Field.Body.Required,
			),
		).toBe(true);

		expect(
			Object.keys(ErrorTaxonomy).includes("common.filesystem.io"),
		).toBe(true);
	});
});
