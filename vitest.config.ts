/**
 * # Common/vitest.config.ts: Vitest configuration for the `Element/Common` tests.
 *
 * @module vitest.config
 *
 * ## Contract
 *
 * - `default`: `defineConfig` with `test.environment: "node"`, `test.globals: false`, and `test.include: ["tests/**/*.test.ts"]`.
 *
 * ## Limits
 *
 * - Configures no coverage, aliases, setup files, or reporters; only `tests/**/*.test.ts` under this directory is discovered.
 */

import { defineConfig } from "vitest/config";

/** Vitest config: Node environment, explicit imports, `tests/**/*.test.ts` only. */
export default defineConfig({
	test: {
		environment: "node",
		globals: false,
		include: ["tests/**/*.test.ts"],
	},
});
