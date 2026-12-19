/**
 * # Common/vitest.config.ts: Vitest configuration for the `Element/Common` tests.
 *
 * @module vitest.config
 *
 * ## Contract
 *
 * - `default`: `defineConfig` with `test.environment: "node"`, `test.globals: false`, and `test.include` covering `*.test.ts` under `tests/` recursively.
 *
 * ## Limits
 *
 * - Configures no coverage, aliases, setup files, or reporters; only `*.test.ts` under `tests/` is discovered.
 */

import { defineConfig } from "vitest/config";

/**
 * Vitest config: Node environment, explicit imports, tests under `tests/` only.
 */
export default defineConfig({
	test: {
		environment: "node",
		globals: false,
		include: ["tests/**/*.test.ts"],
	},
});
