/**
 * # Common/tests/TraceMark.test.ts: the shared performance-mark owner records debug and always-on marks.
 *
 * @module Common/tests/TraceMark.test
 *
 * ## Contract
 *
 * - `Mark(Tag, Message)` records `land:<Tag>:<Message>` even without `__DEV__`.
 * - Default `TraceMark(Tag, Message)` records nothing when `__DEV__` is undefined (production fold) and delegates to `Mark` when `__DEV__` is true.
 * - `MUST` fail on any violation; no silent skip.
 */

import { describe, expect, it } from "vitest";

import TraceMark, { Mark } from "../TypeScript/Function/TraceMark.js";

describe("TraceMark", () => {
	it("Mark records an unguarded land:<Tag>:<Message> mark", () => {
		const Tag = `test-${Date.now()}`;

		Mark(Tag, "always");

		expect(
			performance.getEntriesByName(`land:${Tag}:always`).length,
		).toBeGreaterThan(0);
	});

	it("TraceMark drops the mark outside a debug build", () => {
		const Tag = `test-${Date.now()}`;

		TraceMark(Tag, "guarded");

		expect(performance.getEntriesByName(`land:${Tag}:guarded`).length).toBe(
			0,
		);
	});
});
