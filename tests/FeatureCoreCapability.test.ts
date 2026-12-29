/**
 * # Common/tests/FeatureCoreCapability.test.ts: compact FeatureCore capability vocabulary tests.
 *
 * @module Common/tests/FeatureCoreCapability
 *
 * ## Contract
 *
 * - The compact `FeatureCore/Capability.ts` module carries the declared
 *   capability names, domains, defaults and allowed values in registry order.
 * - `IsCapabilityName`, `CapabilityDefaultOf`, `CapabilityValuesOf` and
 *   `CapabilityAccepts` resolve declared capabilities and refuse unknown names.
 * - `FeatureCore/Runtime.ts` re-exports the same bindings (identity), so
 *   existing imports keep working without duplicating the capability table.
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
	it("keeps the registry capability names and order", () => {
		expect(Capability.CapabilityName.IPC).toBe("IPC");

		expect(Capability.CapabilityName.WebSocket).toBe("WebSocket");

		expect(Capability.CapabilityNames).toEqual(
			Object.values(Capability.CapabilityName),
		);

		expect(Capability.CapabilityNames.indexOf("IPC")).toBeGreaterThanOrEqual(
			0,
		);

		expect(Capability.CapabilityNames.indexOf("IPC")).toBeLessThan(
			Capability.CapabilityNames.indexOf("WebSocket"),
		);
	});

	it("carries capability domains, defaults and allowed values", () => {
		expect(Capability.CapabilityDomain.IPC).toBe("Transport");

		expect(Capability.CapabilityDomain.WebSocket).toBe("Transport");

		expect(Capability.CapabilityDefault.IPC).toBe("Mountain");

		expect(Capability.CapabilityDefault.WebSocket).toBe("Disabled");

		expect(Capability.CapabilityValues.IPC).toEqual([
			"Mountain",
			"NodeDeferred",
			"Node",
		]);

		expect(Capability.CapabilityValues.WebSocket).toEqual([
			"Disabled",
			"Mountain",
			"Mist",
		]);
	});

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

		expect(
			Capability.CapabilityAccepts("MissingCapability", "Mist"),
		).toBe(false);
	});

	it("re-exports the same bindings from the runtime capability API", () => {
		expect(Runtime.CapabilityName).toBe(Capability.CapabilityName);

		expect(Runtime.CapabilityNames).toBe(Capability.CapabilityNames);

		expect(Runtime.CapabilityDomain).toBe(Capability.CapabilityDomain);

		expect(Runtime.CapabilityDefault).toBe(Capability.CapabilityDefault);

		expect(Runtime.CapabilityValues).toBe(Capability.CapabilityValues);

		expect(Runtime.IsCapabilityName).toBe(Capability.IsCapabilityName);

		expect(Runtime.CapabilityDefaultOf).toBe(Capability.CapabilityDefaultOf);

		expect(Runtime.CapabilityValuesOf).toBe(Capability.CapabilityValuesOf);

		expect(Runtime.CapabilityAccepts).toBe(Capability.CapabilityAccepts);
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
