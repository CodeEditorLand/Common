/**
 * # Common/tests/EnvironmentRegistry.test.ts: generated environment registry reader split tests.
 *
 * @module Common/tests/EnvironmentRegistry
 *
 * ## Contract
 *
 * - The generic `ReadEnvironment`/`ReadEnvironmentText` accessors and the raw
 *   `process.env` helper live in `EnvironmentRegistry/Reader.ts`; the main
 *   `EnvironmentRegistry.ts` projection re-exports the generic accessors and
 *   keeps the typed per-variable readers.
 */

import { describe, expect, it } from "vitest";

import * as GeneratedEnvironmentRegistry from "../TypeScript/Generated/EnvironmentRegistry.js";

import {
	ReadEnvironment,
	ReadEnvironmentText,
} from "../TypeScript/Generated/EnvironmentRegistry/Reader.js";

describe("EnvironmentRegistry", () => {
	it("re-exports the compact reader module from the main projection", () => {
		expect(GeneratedEnvironmentRegistry.ReadEnvironment).toBe(ReadEnvironment);

		expect(GeneratedEnvironmentRegistry.ReadEnvironmentText).toBe(
			ReadEnvironmentText,
		);

		expect(ReadEnvironment()).toBe(process.env);
	});

	it("reads a typed variable through the generated accessors", () => {
		const Previous = process.env.LAND_DRIVE_DELAY_MS;

		try {
			process.env.LAND_DRIVE_DELAY_MS = "250";

			expect(GeneratedEnvironmentRegistry.ReadLandDriveDelayMilliseconds()).toBe(
				250,
			);

			expect(ReadEnvironmentText("LAND_DRIVE_DELAY_MS")).toBe("250");
		} finally {
			if (Previous === undefined) delete process.env.LAND_DRIVE_DELAY_MS;
			else process.env.LAND_DRIVE_DELAY_MS = Previous;
		}
	});
});
