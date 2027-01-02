/**
 * # Common/tests/ContextKey.test.ts: generated shared context-key catalog contract.
 *
 * @module Common/tests/ContextKey
 *
 * ## Contract
 *
 * - The generated `ContextKeys` catalog is sorted, unique and agrees with
 *   `ContextKeyCount`; upstream row counts and Rust/TypeScript parity are owned
 *   by the `Maintain Codegen Identity` generator and its freshness gate.
 * - `ContainsContextKey` binary-searches the exact id, including upstream's
 *   trailing-space `extensionResultListFocused ` key.
 *
 * ## Limits
 *
 * - Runtime behaviour over the generated module only; no repository source read.
 */

import { describe, expect, it } from "vitest";

import {
	ContainsContextKey,
	ContextKeyCount,
	ContextKeys,
} from "../TypeScript/Generated/ContextKey.js";

describe("generated context-key catalog", () => {
	it("keeps the catalog sorted, unique and counted", () => {
		expect(ContextKeys.length).toBeGreaterThan(0);

		expect(ContextKeyCount).toBe(ContextKeys.length);

		expect(new Set(ContextKeys).size).toBe(ContextKeys.length);

		expect(ContextKeys).toEqual([...ContextKeys].sort());
	});

	it("binary-searches exact ids including the upstream trailing-space key", () => {
		expect(ContainsContextKey("activeEditor")).toBe(true);

		expect(ContainsContextKey("extensionResultListFocused ")).toBe(true);

		expect(ContainsContextKey("extensionResultListFocused")).toBe(false);

		expect(ContainsContextKey("notARealContextKey")).toBe(false);
	});
});
