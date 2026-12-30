/**
 * # Common/tests/FeatureCoreCapability.test.ts: compact FeatureCore capability behavior tests.
 *
 * @module Common/tests/FeatureCoreCapability
 *
 * ## Contract
 *
 * - `IsCapabilityName`, `CapabilityDefaultOf`, `CapabilityValuesOf` and
 *   `CapabilityAccepts` resolve declared capabilities and refuse unknown names.
 * - `CapabilityValue` resolves one generated profile through the compact
 *   vocabulary and refuses unknown profiles and capability names.
 *
 * ## Limits
 *
 * - Static generated-module contract only; profile feature rows are covered by
 *   the Maintain FeatureCore render tests and regeneration gates.
 */

import { describe, expect, it } from "vitest";

import * as Capability from "../TypeScript/Generated/FeatureCore/Capability.js";

import * as Runtime from "../TypeScript/Generated/FeatureCore/Runtime.js";

describe("FeatureCore capability module", () => {
	it("resolves declared capabilities and refuses unknown names", () => {
		expect(Capability.IsCapabilityName("IPC")).toBe(true);

		expect(Capability.IsCapabilityName("MissingCapability")).toBe(false);

		expect(Capability.CapabilityDefaultOf("IPC")).toBe("Mountain");

		expect(
			Capability.CapabilityDefaultOf("MissingCapability"),
		).toBeUndefined();

		expect(Capability.CapabilityValuesOf("WebSocket")).toEqual([
			"Disabled",

			"Mountain",

			"Mist",
		]);

		expect(
			Capability.CapabilityValuesOf("MissingCapability"),
		).toBeUndefined();

		expect(Capability.CapabilityAccepts("WebSocket", "Mist")).toBe(true);

		expect(Capability.CapabilityAccepts("WebSocket", "Bogus")).toBe(false);

		expect(Capability.CapabilityAccepts("MissingCapability", "Mist")).toBe(
			false,
		);
	});

	it("resolves profile capability values through the compact vocabulary", () => {
		const Resolved = Runtime.CapabilityValue("debug", "IPC");

		expect(Resolved).toBeDefined();

		expect(Capability.CapabilityAccepts("IPC", Resolved ?? "")).toBe(true);

		expect(
			Runtime.CapabilityValue("debug", "MissingCapability"),
		).toBeUndefined();

		expect(
			Runtime.CapabilityValue("missing-profile", "IPC"),
		).toBeUndefined();
	});
});
