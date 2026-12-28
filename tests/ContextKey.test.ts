/**
 * # Common/tests/ContextKey.test.ts: generated shared context-key catalog contract.
 *
 * @module Common/tests/ContextKey
 *
 * ## Contract
 *
 * - The generated Rust and TypeScript catalogs carry the same 1,281 sorted
 *   context keys declared by pinned upstream VS Code (`new RawContextKey(...)`
 *   declarations).
 * - `ContainsContextKey` binary-searches the exact id, including upstream's
 *   trailing-space `extensionResultListFocused ` key.
 *
 * ## Limits
 *
 * - Static read of the generated artifacts; does not run
 *   `Maintain Codegen Identity` or read `Target/Knowledge.redb`.
 */

import { readFileSync } from "node:fs";

import { dirname, join, resolve } from "node:path";

import { fileURLToPath } from "node:url";

import { describe, expect, it } from "vitest";

import {
	ContainsContextKey,
	ContextKeyCount,
	ContextKeys,
} from "../TypeScript/Generated/ContextKey.js";

const CommonRoot = resolve(dirname(fileURLToPath(import.meta.url)), "..");

describe("generated context-key catalog", () => {
	it("holds the 1,281 sorted upstream context keys", () => {
		expect(ContextKeyCount).toBe(1281);

		expect(ContextKeys.length).toBe(1281);

		expect(new Set(ContextKeys).size).toBe(1281);

		expect(ContextKeys).toEqual([...ContextKeys].sort());
	});

	it("binary-searches exact ids including the upstream trailing-space key", () => {
		expect(ContainsContextKey("activeEditor")).toBe(true);

		expect(ContainsContextKey("extensionResultListFocused ")).toBe(true);

		expect(ContainsContextKey("extensionResultListFocused")).toBe(false);

		expect(ContainsContextKey("notARealContextKey")).toBe(false);
	});

	it("keeps the Rust catalog in lockstep with the TypeScript catalog", () => {
		const Rust = readFileSync(
			join(
				CommonRoot,

				"Configuration",

				"Source",

				"Generated",

				"ContextKey.rs",
			),

			"utf8",
		);

		expect(Rust).toContain("pub const CONTEXT_KEY_COUNT:usize = 1281;");

		expect(Rust).toContain("pub fn Contains(ID:&str) -> bool");

		const RustIds = [...Rust.matchAll(/^\t"((?:[^"\\]|\\.)*)",$/gm)].map(
			(Each) => JSON.parse(`"${Each[1]}"`),
		);

		expect(RustIds).toEqual([...ContextKeys]);
	});
});
