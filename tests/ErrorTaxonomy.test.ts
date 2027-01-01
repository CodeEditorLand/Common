/**
 * # Common/tests/ErrorTaxonomy.test.ts: generated error-taxonomy contract tests.
 *
 * @module Common/tests/ErrorTaxonomy.test
 *
 * ## Contract
 *
 * - The generated `ErrorTaxonomy.ts` is identical in codes to the authored Rust rows in `Substrate/Hosted/Source/ErrorTaxonomy.rs`.
 * - `SerializeError` maps thrown strings, `Error` instances, legacy tagged errors and wire payloads onto one `ErrorWire` with a known code; unknown codes resolve to `common.internal.unknown` with `rawCode` preserved.
 * - `ParseWireError` round-trips every serialized wire and is idempotent.
 * - gRPC, HTTP, Tauri, RPC and legacy-type lookups resolve known codes and map unknown values to the catch-all.
 *
 * ## Limits
 *
 * - Reads the authored Rust rows statically; does not run the Rust renderer (the Rust extracted test covers rendering).
 */

import { readFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";

import { describe, expect, it } from "vitest";

import { ValidateContainer } from "../TypeScript/Function/Container.js";
import {
	ErrorCode,
	ErrorCodes,
	ErrorTaxonomy,
	FindError,
	FromgRPCStatus,
	FromHTTPStatus,
	FromLegacyErrorType,
	FromRPCCode,
	FromTauriCode,
	ParseWireError,
	RenderErrorMessage,
	ResolveErrorCode,
	SerializeError,
	ToErrorWireJSON,
	UnknownErrorCode,
} from "../TypeScript/Function/ErrorTaxonomy.js";

const LandRoot = resolve(dirname(fileURLToPath(import.meta.url)), "../../..");

const RustTaxonomy = readFileSync(
	resolve(LandRoot, "Substrate/Hosted/Source/ErrorTaxonomy.rs"),

	"utf8",
);

const GeneratedRust = readFileSync(
	resolve(
		LandRoot,

		"Element/Common/Configuration/Source/Generated/ErrorTaxonomy.rs",
	),

	"utf8",
);

describe("generated error taxonomy", () => {
	it("matches the authored Rust rows one-to-one", () => {
		const Authored = [
			...RustTaxonomy.matchAll(
				/Code:\s*"([^"]+)",\s*Variant:\s*"([^"]+)"/g,
			),
		].map((Match) => Match[1]);

		expect(Authored.length).toBe(34);

		expect([...ErrorCodes].sort()).toEqual([...Authored].sort());

		for (const Code of Authored) {
			expect(GeneratedRust).toContain(`"${Code}"`);

			expect(
				ErrorTaxonomy[Code as keyof typeof ErrorTaxonomy],
			).toBeDefined();
		}

		expect(new Set(ErrorCodes).size).toBe(ErrorCodes.length);

		expect(ErrorTaxonomy[UnknownErrorCode].Body.variant).toBe("Unknown");
	});

	it("projects a named ErrorCode constant for every taxonomy row", () => {
		const Entries = Object.entries(ErrorCode);

		expect(Entries.length).toBe(ErrorCodes.length);

		for (const [Variant, Code] of Entries) {
			expect(ErrorTaxonomy[Code].Body.variant).toBe(Variant);
		}
	});

	it("keeps gRPC/HTTP/Tauri/RPC mappings on every descriptor", () => {
		for (const Code of ErrorCodes) {
			const Descriptor = ErrorTaxonomy[Code];

			expect(ValidateContainer(Descriptor).Valid).toBe(true);

			expect(Descriptor.Body.code).toBe(Code);

			expect(Descriptor.Body.grpcCode).toBeGreaterThanOrEqual(1);

			expect(Descriptor.Body.grpcCode).toBeLessThanOrEqual(16);

			expect(Descriptor.Body.httpStatus).toBeGreaterThanOrEqual(400);

			expect(Descriptor.Body.tauriCode.length).toBeGreaterThan(0);

			expect(Descriptor.Body.rpcCode.length).toBeGreaterThan(0);

			expect(Descriptor.Body.messageTemplate.length).toBeGreaterThan(0);
		}
	});

	it("resolves known wire codes and unknown codes to the catch-all", () => {
		expect(FindError("common.filesystem.not-found")?.Body.variant).toBe(
			"FileSystemNotFound",
		);

		expect(FindError("common.no-such-code")).toBeUndefined();

		expect(ResolveErrorCode("common.no-such-code").Body.code).toBe(
			UnknownErrorCode,
		);

		expect(FromgRPCStatus(5).Body.code).toBe("common.filesystem.not-found");

		expect(FromgRPCStatus(4).Body.code).toBe("common.transport.timeout");

		expect(FromgRPCStatus(99).Body.code).toBe(UnknownErrorCode);

		expect(FromHTTPStatus(404).Body.code).toBe(
			"common.filesystem.not-found",
		);

		expect(FromHTTPStatus(504).Body.code).toBe("common.transport.timeout");

		expect(FromHTTPStatus(599).Body.code).toBe(UnknownErrorCode);

		expect(FromTauriCode("FS_NOT_FOUND").Body.code).toBe(
			"common.filesystem.not-found",
		);

		expect(FromTauriCode("NO_SUCH_TAURI_CODE").Body.code).toBe(
			UnknownErrorCode,
		);

		expect(FromRPCCode("TIMEOUT").Body.code).toBe(
			"common.transport.timeout",
		);

		expect(FromRPCCode("NO_SUCH_RPC_CODE").Body.code).toBe(
			UnknownErrorCode,
		);

		expect(FromLegacyErrorType("NotFound").Body.code).toBe(
			"common.filesystem.not-found",
		);

		expect(FromLegacyErrorType("Timeout").Body.code).toBe(
			"common.transport.timeout",
		);

		expect(FromLegacyErrorType("NoSuchLegacyType").Body.code).toBe(
			UnknownErrorCode,
		);
	});

	it("renders message templates by name and keeps missing placeholders", () => {
		expect(
			RenderErrorMessage("common.filesystem.not-found", {
				Path: "/tmp/a",
			}),
		).toBe("Resource not found: /tmp/a");

		expect(RenderErrorMessage("common.filesystem.not-found")).toBe(
			"Resource not found: {Path}",
		);

		expect(
			RenderErrorMessage("common.argument.invalid", {
				ArgumentName: "Count",
				Reason: "must be positive",
			}),
		).toBe("Invalid argument 'Count': must be positive");
	});

	it("serializes thrown strings, Error instances, legacy tags and wire payloads", () => {
		expect(SerializeError("Resource not found: /x").Body).toMatchObject({
			code: "common.filesystem.not-found",
			message: "Resource not found: /x",
		});

		expect(
			SerializeError("common.transport.timeout: deadline reached"),
		).toMatchObject({
			code: "common.transport.timeout",
			message: "deadline reached",
		});

		expect(
			SerializeError("something entirely unexpected").Body,
		).toMatchObject({
			code: UnknownErrorCode,
			message: "something entirely unexpected",
		});

		expect(
			SerializeError(new Error("Permission denied for /x")),
		).toMatchObject({
			code: "common.filesystem.permission-denied",
			message: "Permission denied for /x",
		});

		expect(
			SerializeError({ id: "abc", type: "NotFound" }).Body,
		).toMatchObject({
			code: "common.filesystem.not-found",
			message: "Resource not found: abc",
		});

		expect(SerializeError({ ms: 25, type: "Timeout" }).Body).toMatchObject({
			code: "common.transport.timeout",
			message: "Operation timed out after 25 ms",
		});

		expect(
			SerializeError({ context: "cache", type: "StateLockPoisoned" }),
		).toMatchObject({
			code: "common.state.lock-poisoned",
			message: "Internal state access error (e.g., lock poisoned): cache",
		});

		expect(
			SerializeError({ message: "boom", type: "UnhandledError" }),
		).toMatchObject({ code: UnknownErrorCode, message: "boom" });

		expect(
			SerializeError({
				code: "common.rpc.handler-failed",
				details: { Method: "ping" },
				message: "failed",
			}),
		).toEqual({
			category: "rpc",
			code: "common.rpc.handler-failed",
			details: { Method: "ping" },
			message: "failed",
			severity: "error",
		});

		expect(SerializeError(42).Body).toMatchObject({
			code: UnknownErrorCode,
			message: "42",
		});
	});

	it("preserves unknown wire codes as rawCode and round-trips through ParseWireError", () => {
		const UnknownWire = SerializeError({
			code: "vendor.custom-failure",
			details: { Detail: 7 },
			message: "vendor said no",
		});

		expect(UnknownWire.Body).toEqual({
			category: "internal",
			code: UnknownErrorCode,
			details: { Detail: "7" },
			message: "vendor said no",
			rawCode: "vendor.custom-failure",
			severity: "error",
		});

		expect(ParseWireError(ToErrorWireJSON(UnknownWire))).toEqual(
			UnknownWire,
		);

		expect(
			SerializeError(ParseWireError(ToErrorWireJSON(UnknownWire))).Body,
		).toEqual(UnknownWire.Body);

		const Inputs: unknown[] = [
			"Resource not found: /x",
			"plain failure text",
			new Error("timed out waiting"),
			{ id: "abc", type: "NotFound" },
			{
				code: "common.filesystem.permission-denied",
				details: { Path: "/x" },
				message: "denied",
			},
			ToErrorWireJSON(UnknownWire),
			{
				code: UnknownErrorCode,
				message: "still unknown",
				rawCode: "legacy.code",
			},
		];

		for (const Input of Inputs) {
			const Wire = SerializeError(Input);

			expect(ParseWireError(ToErrorWireJSON(Wire))).toEqual(Wire);

			expect(
				ParseWireError(JSON.stringify(ToErrorWireJSON(Wire))),
			).toEqual(Wire);

			expect(
				SerializeError(ParseWireError(ToErrorWireJSON(Wire))).Body,
			).toEqual(Wire.Body);

			expect(ErrorTaxonomy[Wire.Body.code]).toBeDefined();

			expect(Wire.Body.message.length).toBeGreaterThan(0);
		}
	});
});
