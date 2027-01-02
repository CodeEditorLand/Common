/**
 * # Common/tests/EnvironmentRegistry.test.ts: generated environment registry reader/writer and owner split tests.
 *
 * @module Common/tests/EnvironmentRegistry
 *
 * ## Contract
 *
 * - The generic `ReadEnvironment`/`ReadEnvironmentText`/`WriteEnvironmentText`/
 *   `ReplaceEnvironment` accessors and the raw `process.env` helpers live in
 *   `EnvironmentRegistry/Reader.ts`; each owner's scalar constants and typed
 *   accessors live in `EnvironmentRegistry/<Owner>.ts`; the main
 *   `EnvironmentRegistry.ts` projection emits the canonical
 *   `Container<EnvironmentRowKind>` rows (`EnvironmentValues`, `Body` access,
 *   `CreateEnvironmentRow`, `DecodeEnvironmentRow`, `FindEnvironmentRow`) and
 *   re-exports both helper modules.
 */

import { describe, expect, it } from "vitest";

import * as GeneratedEnvironmentRegistry from "../TypeScript/Generated/EnvironmentRegistry.js";
import { ReadLandDriveDelayMilliseconds } from "../TypeScript/Generated/EnvironmentRegistry/Cocoon.js";
import {
	ReadEnvironment,
	ReadEnvironmentText,
	ReplaceEnvironment,
	WriteEnvironmentText,
} from "../TypeScript/Generated/EnvironmentRegistry/Reader.js";

describe("EnvironmentRegistry", () => {
	it("re-exports the compact reader/writer and owner modules from the main projection", () => {
		expect(GeneratedEnvironmentRegistry.ReadEnvironment).toBe(
			ReadEnvironment,
		);

		expect(GeneratedEnvironmentRegistry.ReadEnvironmentText).toBe(
			ReadEnvironmentText,
		);

		expect(GeneratedEnvironmentRegistry.WriteEnvironmentText).toBe(
			WriteEnvironmentText,
		);

		expect(GeneratedEnvironmentRegistry.ReplaceEnvironment).toBe(
			ReplaceEnvironment,
		);

		expect(
			GeneratedEnvironmentRegistry.ReadLandDriveDelayMilliseconds,
		).toBe(ReadLandDriveDelayMilliseconds);

		expect(ReadEnvironment()).toBe(process.env);

		const Reactor =
			GeneratedEnvironmentRegistry.FindEnvironmentRow(
				"LAND_REACTOR_BUILD",
			);

		expect(Reactor?.Body.Name).toBe("LAND_REACTOR_BUILD");

		expect(Reactor?.Body.Symbol).toBe("ReadLandReactorBuild");

		expect(Reactor?.Body.Owner).toBe("Hosted");

		expect(Reactor?.Body.Kind).toBe("Boolean");

		expect(Reactor?.Body.Default).toBe("true");

		expect(Reactor?.Body.Scope).toBe("Runtime");

		expect(
			GeneratedEnvironmentRegistry.FindEnvironmentRow(
				"LAND_DRIVE_DELAY_MS",
			)?.Body.Symbol,
		).toBe("ReadLandDriveDelayMilliseconds");

		expect(
			GeneratedEnvironmentRegistry.EnvironmentValues.every(
				(Row) => Row.Body.Name.length > 0,
			),
		).toBe(true);
	});

	it("reads a typed variable through the generated accessors", () => {
		const Previous = process.env.LAND_DRIVE_DELAY_MS;

		try {
			process.env.LAND_DRIVE_DELAY_MS = "250";

			expect(ReadLandDriveDelayMilliseconds()).toBe(250);

			expect(ReadEnvironmentText("LAND_DRIVE_DELAY_MS")).toBe("250");
		} finally {
			if (Previous === undefined) delete process.env.LAND_DRIVE_DELAY_MS;
			else process.env.LAND_DRIVE_DELAY_MS = Previous;
		}
	});

	it("writes one variable on the process environment by default", () => {
		const Previous = process.env.LAND_DRIVE_DELAY_MS;

		try {
			WriteEnvironmentText("LAND_DRIVE_DELAY_MS", "500");

			expect(ReadLandDriveDelayMilliseconds()).toBe(500);
		} finally {
			if (Previous === undefined) delete process.env.LAND_DRIVE_DELAY_MS;
			else process.env.LAND_DRIVE_DELAY_MS = Previous;
		}
	});

	it("replaces every entry of an explicit environment record in place", () => {
		const Target: Record<string, string | undefined> = {
			Old: "value",

			Stale: "stale",
		};

		const Source: Record<string, string | undefined> = {
			Fresh: "next",

			LAND_DRIVE_DELAY_MS: "750",
		};

		ReplaceEnvironment(Target, Source);

		expect(Target).toEqual(Source);

		expect(Target).not.toBe(Source);
	});
});
