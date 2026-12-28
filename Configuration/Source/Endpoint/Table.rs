//! # Common::Endpoint::Table: the authored fixed-endpoint rows
//!
//! ## Contract
//!
//! - `Rows`: Mountain gRPC `50051` (`NetworkMountainPort`, aliases
//!   `MOUNTAIN_GRPC_PORT` and `LAND_MOUNTAIN_GRPC`, gRPC, Mountain/Vine);
//!   Cocoon gRPC `50052` (`COCOON_GRPC_PORT`, alias `NetworkCocoonPort`, gRPC,
//!   Cocoon/Mountain); Mountain DebugREPL server `5051` (`DebugREPLPort`, TCP,
//!   Mountain); its functional-smoke probe default `5052` (`LAND_REPL_PORT`,
//!   TCP, Mountain/Test); Node inspector/CDP `9229` (`LAND_CDP_PORT`, CDP,
//!   Water/Harness).
//! - `MUST` pass `Validate::Fn`; duplicate bindings or overrides are refused.
//!
//! ## Limits
//!
//! - Dynamic ephemeral listeners are not rows.

use super::Row::Row;

/// The one authored endpoint table.
pub const Rows:&[Row] = &[
	Row {
		Service:"MountainGRPC",
		DefaultPort:50051,
		EnvironmentOverride:"NetworkMountainPort",
		Aliases:&["MOUNTAIN_GRPC_PORT", "LAND_MOUNTAIN_GRPC"],
		Protocol:"gRPC",
		Owner:"Mountain/Vine",
	},
	Row {
		Service:"CocoonGRPC",
		DefaultPort:50052,
		EnvironmentOverride:"COCOON_GRPC_PORT",
		Aliases:&["NetworkCocoonPort"],
		Protocol:"gRPC",
		Owner:"Cocoon/Mountain",
	},
	Row {
		Service:"MountainDebugREPL",
		DefaultPort:5051,
		EnvironmentOverride:"DebugREPLPort",
		Aliases:&[],
		Protocol:"TCP",
		Owner:"Mountain",
	},
	Row {
		Service:"MountainDebugREPLProbe",
		DefaultPort:5052,
		EnvironmentOverride:"LAND_REPL_PORT",
		Aliases:&[],
		Protocol:"TCP",
		Owner:"Mountain/Test",
	},
	Row {
		Service:"NodeInspectorCDP",
		DefaultPort:9229,
		EnvironmentOverride:"LAND_CDP_PORT",
		Aliases:&[],
		Protocol:"CDP",
		Owner:"Water/Harness",
	},
];
