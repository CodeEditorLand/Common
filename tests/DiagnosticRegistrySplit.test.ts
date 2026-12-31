/**
 * # Common/tests/DiagnosticRegistrySplit.test.ts: compact diagnostic and error constants stay eager while the full tables stay lazy.
 *
 * @module Common/tests/DiagnosticRegistrySplit.test
 *
 * ## Contract
 *
 * - `RecordDiagnostic.ts` imports and re-exports only the compact
 *   `DiagnosticRegistry/Constants.ts` module (`DiagnosticEvent`,
 *   `DiagnosticEventSeverity`, `DiagnosticDefaultTemplate`,
 *   `RenderDiagnosticMessage`, types); the full `DiagnosticEventRegistry` and
 *   message catalogs stay in `DiagnosticRegistry.ts`.
 * - `DiagnosticRegistry.ts` re-exports the compact module and derives
 *   `DiagnosticMessageDefinitions` templates from `DiagnosticDefaultTemplate`
 *   with identical values and order.
 * - `ErrorTaxonomy.ts` re-exports the compact `ErrorTaxonomy/Constants.ts`
 *   module (`ErrorCode`, `UnknownErrorCode`, `RenderMessageTemplate`); the
 *   descriptor table and serializer stay in `ErrorTaxonomy.ts`.
 *
 * ## Limits
 *
 * - Static module identity and value parity; renderer drift is covered by the
 *   Hosted Rust drift tests.
 */

import { describe, expect, it } from "vitest";

import * as DiagnosticRegistry from "../TypeScript/Function/DiagnosticRegistry.js";

import * as DiagnosticConstants from "../TypeScript/Function/DiagnosticRegistry/Constants.js";

import * as ErrorTaxonomy from "../TypeScript/Function/ErrorTaxonomy.js";

import * as ErrorTaxonomyConstants from "../TypeScript/Function/ErrorTaxonomy/Constants.js";

import * as RecordDiagnosticModule from "../TypeScript/Function/RecordDiagnostic.js";

describe("diagnostic registry compact constants split", () => {
	it("re-exports only compact constants from RecordDiagnostic", () => {
		expect(RecordDiagnosticModule.DiagnosticEvent).toBe(
			DiagnosticConstants.DiagnosticEvent,
		);

		expect(RecordDiagnosticModule.DiagnosticEventSeverity).toBe(
			DiagnosticConstants.DiagnosticEventSeverity,
		);

		expect(RecordDiagnosticModule.RenderDiagnosticMessage).toBe(
			DiagnosticConstants.RenderDiagnosticMessage,
		);

		expect("DiagnosticEventRegistry" in RecordDiagnosticModule).toBe(false);

		expect("DiagnosticMessageCatalog" in RecordDiagnosticModule).toBe(
			false,
		);

		expect("MessageCatalog" in RecordDiagnosticModule).toBe(false);
	});

	it("keeps the full registry and message catalog in DiagnosticRegistry.ts", () => {
		expect(DiagnosticRegistry.DiagnosticEvent).toBe(
			DiagnosticConstants.DiagnosticEvent,
		);

		expect(DiagnosticRegistry.RenderDiagnosticMessage).toBe(
			DiagnosticConstants.RenderDiagnosticMessage,
		);

		const Registry = DiagnosticRegistry.DiagnosticEventRegistry;

		const Codes = Object.keys(Registry);

		expect(Codes).toEqual(
			Object.keys(DiagnosticConstants.DiagnosticEventSeverity),
		);

		expect(Codes).toEqual(
			Object.keys(DiagnosticConstants.DiagnosticDefaultTemplate),
		);

		for (const Code of Codes) {
			const Key =
				Code as keyof typeof DiagnosticConstants.DiagnosticEventSeverity;

			const Entry = Registry[Code as keyof typeof Registry];

			expect(DiagnosticConstants.DiagnosticEventSeverity[Key]).toBe(
				Entry.Body.Severity,
			);

			expect(
				DiagnosticRegistry.DiagnosticMessageDefinitions[Code]?.Body
					.DefaultTemplate,
			).toBe(DiagnosticConstants.DiagnosticDefaultTemplate[Key]);
		}
	});

	it("re-exports compact ErrorTaxonomy constants from the full taxonomy module", () => {
		expect(ErrorTaxonomy.ErrorCode).toBe(ErrorTaxonomyConstants.ErrorCode);

		expect(ErrorTaxonomy.UnknownErrorCode).toBe(
			ErrorTaxonomyConstants.UnknownErrorCode,
		);

		expect(ErrorTaxonomy.RenderMessageTemplate).toBe(
			ErrorTaxonomyConstants.RenderMessageTemplate,
		);

		expect("ErrorTaxonomy" in ErrorTaxonomyConstants).toBe(false);

		expect(ErrorTaxonomy.ErrorTaxonomy).toBeDefined();
	});
});
