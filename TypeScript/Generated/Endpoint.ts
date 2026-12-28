/**
 * # Endpoint: generated fixed-endpoint constants
 *
 * Projected from `Common::Endpoint::Table` by `Maintain Codegen Endpoint`.
 * Do not edit by hand.
 */

export interface EndpointRow {
	readonly Service: string;

	readonly DefaultPort: number;

	readonly EnvironmentOverride: string;

	readonly Aliases: readonly string[];

	readonly Protocol: string;

	readonly Owner: string;
}

export const Endpoints: readonly EndpointRow[] = [
	{ Service: "MountainGRPC", DefaultPort: 50051, EnvironmentOverride: "NetworkMountainPort", Aliases: ["MOUNTAIN_GRPC_PORT", "LAND_MOUNTAIN_GRPC"], Protocol: "gRPC", Owner: "Mountain/Vine" },
	{ Service: "CocoonGRPC", DefaultPort: 50052, EnvironmentOverride: "COCOON_GRPC_PORT", Aliases: ["NetworkCocoonPort"], Protocol: "gRPC", Owner: "Cocoon/Mountain" },
	{ Service: "AirGRPC", DefaultPort: 50053, EnvironmentOverride: "AIR_GRPC_PORT", Aliases: [], Protocol: "gRPC", Owner: "Air/Vine" },
	{ Service: "MountainDebugREPL", DefaultPort: 5051, EnvironmentOverride: "DebugREPLPort", Aliases: [], Protocol: "TCP", Owner: "Mountain" },
	{ Service: "MountainDebugREPLProbe", DefaultPort: 5052, EnvironmentOverride: "LAND_REPL_PORT", Aliases: [], Protocol: "TCP", Owner: "Mountain/Test" },
	{ Service: "WebView2CDP", DefaultPort: 9222, EnvironmentOverride: "CdpPort", Aliases: [], Protocol: "CDP", Owner: "Mountain" },
	{ Service: "NodeInspectorCDP", DefaultPort: 9229, EnvironmentOverride: "LAND_CDP_PORT", Aliases: [], Protocol: "CDP", Owner: "Water/Harness" },
];

export const MountainGRPC_DefaultPort = 50051;

export const MountainGRPC_EnvironmentOverride = "NetworkMountainPort";

export const CocoonGRPC_DefaultPort = 50052;

export const CocoonGRPC_EnvironmentOverride = "COCOON_GRPC_PORT";

export const AirGRPC_DefaultPort = 50053;

export const AirGRPC_EnvironmentOverride = "AIR_GRPC_PORT";

export const MountainDebugREPL_DefaultPort = 5051;

export const MountainDebugREPL_EnvironmentOverride = "DebugREPLPort";

export const MountainDebugREPLProbe_DefaultPort = 5052;

export const MountainDebugREPLProbe_EnvironmentOverride = "LAND_REPL_PORT";

export const WebView2CDP_DefaultPort = 9222;

export const WebView2CDP_EnvironmentOverride = "CdpPort";

export const NodeInspectorCDP_DefaultPort = 9229;

export const NodeInspectorCDP_EnvironmentOverride = "LAND_CDP_PORT";

const Find = (Service: string): EndpointRow => {
	const Row = Endpoints.find((Each) => Each.Service === Service);

	if (Row === undefined) {
		throw new Error(`Endpoint:Unknown:${Service}`);
	}

	return Row;
};

export const EndpointDefaultPort = (Service: string): number =>
	Find(Service).DefaultPort;

export const EndpointEnvironmentOverride = (Service: string): string =>
	Find(Service).EnvironmentOverride;
