/**
 * # Common/tests/Endpoint.test.ts: generated fixed-endpoint table and compact constants tests.
 *
 * @module Common/tests/Endpoint
 *
 * ## Contract
 *
 * - The scalar endpoint constants live in `Endpoint/Constants.ts`; the main
 *   `Endpoint.ts` projection re-exports them and keeps the table and resolvers.
 * - `EndpointDefaultPort` and `EndpointEnvironmentOverride` resolve through the
 *   generated table.
 */

import { describe, expect, it } from "vitest";

import * as GeneratedEndpoint from "../TypeScript/Generated/Endpoint.js";
import {
	CocoongRPC_DefaultPort,
	MistDNS_DefaultPort,
	MountaingRPC_DefaultPort,
} from "../TypeScript/Generated/Endpoint/Constants.js";

describe("Endpoint", () => {
	it("re-exports the compact constants module from the main projection", () => {
		expect(GeneratedEndpoint.MountaingRPC_DefaultPort).toBe(
			MountaingRPC_DefaultPort,
		);

		expect(GeneratedEndpoint.CocoongRPC_DefaultPort).toBe(
			CocoongRPC_DefaultPort,
		);

		expect(GeneratedEndpoint.MistDNS_DefaultPort).toBe(
			MistDNS_DefaultPort,
		);

		expect(MountaingRPC_DefaultPort).toBe(50051);

		expect(CocoongRPC_DefaultPort).toBe(50052);

		expect(MistDNS_DefaultPort).toBe(5380);
	});

	it("resolves default ports and environment overrides from the table", () => {
		expect(GeneratedEndpoint.EndpointDefaultPort("MountaingRPC")).toBe(
			50051,
		);

		expect(
			GeneratedEndpoint.EndpointEnvironmentOverride("CocoongRPC"),
		).toBe("COCOON_GRPC_PORT");

		expect(GeneratedEndpoint.EndpointDefaultPort("WebView2CDP")).toBe(9222);

		expect(
			GeneratedEndpoint.EndpointEnvironmentOverride("WebView2CDP"),
		).toBe("CdpPort");

		expect(GeneratedEndpoint.EndpointDefaultPort("MistDNS")).toBe(5380);

		expect(
			GeneratedEndpoint.EndpointEnvironmentOverride("MistDNS"),
		).toBe("MistDNSPort");
	});
});
