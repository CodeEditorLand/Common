//! # Endpoint: generated fixed-endpoint constants
//!
//! Projected from `Common::Endpoint::Table` by `Maintain Codegen Endpoint`;
//! consume through `Common::Generated::Endpoint`. Do not edit by hand.

/// `MountainGRPC` (gRPC) default port owned by Mountain/Vine.
pub const MountainGRPC_DefaultPort:u16 = 50051;

/// `MountainGRPC` primary environment override.
pub const MountainGRPC_EnvironmentOverride:&str = "NetworkMountainPort";

/// `CocoonGRPC` (gRPC) default port owned by Cocoon/Mountain.
pub const CocoonGRPC_DefaultPort:u16 = 50052;

/// `CocoonGRPC` primary environment override.
pub const CocoonGRPC_EnvironmentOverride:&str = "COCOON_GRPC_PORT";

/// `AirGRPC` (gRPC) default port owned by Air/Vine.
pub const AirGRPC_DefaultPort:u16 = 50053;

/// `AirGRPC` primary environment override.
pub const AirGRPC_EnvironmentOverride:&str = "AIR_GRPC_PORT";

/// `MountainDebugREPL` (TCP) default port owned by Mountain.
pub const MountainDebugREPL_DefaultPort:u16 = 5051;

/// `MountainDebugREPL` primary environment override.
pub const MountainDebugREPL_EnvironmentOverride:&str = "DebugREPLPort";

/// `MountainDebugREPLProbe` (TCP) default port owned by Mountain/Test.
pub const MountainDebugREPLProbe_DefaultPort:u16 = 5052;

/// `MountainDebugREPLProbe` primary environment override.
pub const MountainDebugREPLProbe_EnvironmentOverride:&str = "LAND_REPL_PORT";

/// `WebView2CDP` (CDP) default port owned by Mountain.
pub const WebView2CDP_DefaultPort:u16 = 9222;

/// `WebView2CDP` primary environment override.
pub const WebView2CDP_EnvironmentOverride:&str = "CdpPort";

/// `NodeInspectorCDP` (CDP) default port owned by Water/Harness.
pub const NodeInspectorCDP_DefaultPort:u16 = 9229;

/// `NodeInspectorCDP` primary environment override.
pub const NodeInspectorCDP_EnvironmentOverride:&str = "LAND_CDP_PORT";

/// Number of fixed endpoints.
pub const Count:usize = 7;
