//! # Common::Endpoint::Table: the authored fixed-endpoint rows
//!
//! ## Contract
//!
//! - `Rows`: Mountain gRPC `50051` (`NetworkMountainPort`, aliases
//!   `MOUNTAIN_GRPC_PORT` and `LAND_MOUNTAIN_GRPC`, gRPC, Mountain/Vine);
//!   Cocoon gRPC `50052` (`COCOON_GRPC_PORT`, alias `NetworkCocoonPort`, gRPC,
//!   Cocoon/Mountain); Air gRPC `50053` (`AIR_GRPC_PORT`, gRPC, Air/Vine);
//!   Grove gRPC `50050` (`GROVE_GRPC_PORT`, gRPC, Grove); Mountain DebugREPL
//!   server `5051` (`DebugREPLPort`, TCP, Mountain); its functional-smoke probe
//!   default `5052` (`LAND_REPL_PORT`, TCP, Mountain/Test); the WebView2 debug
//!   CDP listener `9222` (`CdpPort`, CDP, Mountain, debug builds only); Node
//!   inspector/CDP `9229` (`LAND_CDP_PORT`, CDP, Water/Harness).
//! - `MUST` pass `Validate::Fn`; duplicate bindings or overrides are refused.
//!
//! ## Limits
//!
//! - Dynamic ephemeral listeners are not rows; WebView2 CDP is fixed at `9222`
//!   only when debug builds enable it.
//! - Air's existing full-address override `AIR_GRPC_BIND_ADDRESS` is not a
//!   port-only override and is deliberately not an alias of `AIR_GRPC_PORT`.

use super::Row::Row;

/// The one authored endpoint table.
pub const Rows:&[Row] = &[
	Row {

		Service:"MountainGRPC",

		DefaultPort:50051,

		Host:"127.0.0.1",

		EnvironmentOverride:"NetworkMountainPort",

		Aliases:&["MOUNTAIN_GRPC_PORT", "LAND_MOUNTAIN_GRPC"],

		Protocol:"gRPC",

		Owner:"Mountain/Vine",
	},

	Row {

		Service:"CocoonGRPC",

		DefaultPort:50052,

		Host:"127.0.0.1",

		EnvironmentOverride:"COCOON_GRPC_PORT",

		Aliases:&["NetworkCocoonPort"],

		Protocol:"gRPC",

		Owner:"Cocoon/Mountain",
	},

	Row {

		Service:"AirGRPC",

		DefaultPort:50053,

		Host:"[::1]",

		EnvironmentOverride:"AIR_GRPC_PORT",

		Aliases:&[],

		Protocol:"gRPC",

		Owner:"Air/Vine",
	},

	Row {

		Service:"GroveGRPC",

		DefaultPort:50050,

		Host:"127.0.0.1",

		EnvironmentOverride:"GROVE_GRPC_PORT",

		Aliases:&[],

		Protocol:"gRPC",

		Owner:"Grove",
	},

	Row {

		Service:"MountainDebugREPL",

		DefaultPort:5051,

		Host:"127.0.0.1",

		EnvironmentOverride:"DebugREPLPort",

		Aliases:&[],

		Protocol:"TCP",

		Owner:"Mountain",
	},

	Row {

		Service:"MountainDebugREPLProbe",

		DefaultPort:5052,

		Host:"127.0.0.1",

		EnvironmentOverride:"LAND_REPL_PORT",

		Aliases:&[],

		Protocol:"TCP",

		Owner:"Mountain/Test",
	},

	Row {

		Service:"WebView2CDP",

		DefaultPort:9222,

		Host:"127.0.0.1",

		EnvironmentOverride:"CdpPort",

		Aliases:&[],

		Protocol:"CDP",

		Owner:"Mountain",
	},

	Row {

		Service:"NodeInspectorCDP",

		DefaultPort:9229,

		Host:"127.0.0.1",

		EnvironmentOverride:"LAND_CDP_PORT",

		Aliases:&[],

		Protocol:"CDP",

		Owner:"Water/Harness",
	},
];
