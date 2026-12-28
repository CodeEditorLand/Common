//! # Endpoint: generated fixed-endpoint constants
//!
//! Projected from `Common::Endpoint::Table` by `Maintain Codegen Endpoint`;
//! consume through `Common::Generated::Endpoint`. Do not edit by hand.

/// `MountainGRPC` (gRPC) default port owned by Mountain/Vine.
pub const MountainGRPC_DefaultPort:u16 = 50051;

/// `MountainGRPC` default loopback host.
pub const MountainGRPC_DefaultHost:&str = "127.0.0.1";

/// `MountainGRPC` default loopback address (`host:port`).
pub const MountainGRPC_DefaultAddress:&str = "127.0.0.1:50051";

/// `MountainGRPC` loopback IPv6 address (`[::1]:port`).
pub const MountainGRPC_LoopbackV6Address:&str = "[::1]:50051";

/// `MountainGRPC` primary environment override.
pub const MountainGRPC_EnvironmentOverride:&str = "NetworkMountainPort";

/// `CocoonGRPC` (gRPC) default port owned by Cocoon/Mountain.
pub const CocoonGRPC_DefaultPort:u16 = 50052;

/// `CocoonGRPC` default loopback host.
pub const CocoonGRPC_DefaultHost:&str = "127.0.0.1";

/// `CocoonGRPC` default loopback address (`host:port`).
pub const CocoonGRPC_DefaultAddress:&str = "127.0.0.1:50052";

/// `CocoonGRPC` loopback IPv6 address (`[::1]:port`).
pub const CocoonGRPC_LoopbackV6Address:&str = "[::1]:50052";

/// `CocoonGRPC` primary environment override.
pub const CocoonGRPC_EnvironmentOverride:&str = "COCOON_GRPC_PORT";

/// `AirGRPC` (gRPC) default port owned by Air/Vine.
pub const AirGRPC_DefaultPort:u16 = 50053;

/// `AirGRPC` default loopback host.
pub const AirGRPC_DefaultHost:&str = "[::1]";

/// `AirGRPC` default loopback address (`host:port`).
pub const AirGRPC_DefaultAddress:&str = "[::1]:50053";

/// `AirGRPC` loopback IPv6 address (`[::1]:port`).
pub const AirGRPC_LoopbackV6Address:&str = "[::1]:50053";

/// `AirGRPC` primary environment override.
pub const AirGRPC_EnvironmentOverride:&str = "AIR_GRPC_PORT";

/// `GroveGRPC` (gRPC) default port owned by Grove.
pub const GroveGRPC_DefaultPort:u16 = 50050;

/// `GroveGRPC` default loopback host.
pub const GroveGRPC_DefaultHost:&str = "127.0.0.1";

/// `GroveGRPC` default loopback address (`host:port`).
pub const GroveGRPC_DefaultAddress:&str = "127.0.0.1:50050";

/// `GroveGRPC` loopback IPv6 address (`[::1]:port`).
pub const GroveGRPC_LoopbackV6Address:&str = "[::1]:50050";

/// `GroveGRPC` primary environment override.
pub const GroveGRPC_EnvironmentOverride:&str = "GROVE_GRPC_PORT";

/// `MountainDebugREPL` (TCP) default port owned by Mountain.
pub const MountainDebugREPL_DefaultPort:u16 = 5051;

/// `MountainDebugREPL` default loopback host.
pub const MountainDebugREPL_DefaultHost:&str = "127.0.0.1";

/// `MountainDebugREPL` default loopback address (`host:port`).
pub const MountainDebugREPL_DefaultAddress:&str = "127.0.0.1:5051";

/// `MountainDebugREPL` loopback IPv6 address (`[::1]:port`).
pub const MountainDebugREPL_LoopbackV6Address:&str = "[::1]:5051";

/// `MountainDebugREPL` primary environment override.
pub const MountainDebugREPL_EnvironmentOverride:&str = "DebugREPLPort";

/// `MountainDebugREPLProbe` (TCP) default port owned by Mountain/Test.
pub const MountainDebugREPLProbe_DefaultPort:u16 = 5052;

/// `MountainDebugREPLProbe` default loopback host.
pub const MountainDebugREPLProbe_DefaultHost:&str = "127.0.0.1";

/// `MountainDebugREPLProbe` default loopback address (`host:port`).
pub const MountainDebugREPLProbe_DefaultAddress:&str = "127.0.0.1:5052";

/// `MountainDebugREPLProbe` loopback IPv6 address (`[::1]:port`).
pub const MountainDebugREPLProbe_LoopbackV6Address:&str = "[::1]:5052";

/// `MountainDebugREPLProbe` primary environment override.
pub const MountainDebugREPLProbe_EnvironmentOverride:&str = "LAND_REPL_PORT";

/// `WebView2CDP` (CDP) default port owned by Mountain.
pub const WebView2CDP_DefaultPort:u16 = 9222;

/// `WebView2CDP` default loopback host.
pub const WebView2CDP_DefaultHost:&str = "127.0.0.1";

/// `WebView2CDP` default loopback address (`host:port`).
pub const WebView2CDP_DefaultAddress:&str = "127.0.0.1:9222";

/// `WebView2CDP` loopback IPv6 address (`[::1]:port`).
pub const WebView2CDP_LoopbackV6Address:&str = "[::1]:9222";

/// `WebView2CDP` primary environment override.
pub const WebView2CDP_EnvironmentOverride:&str = "CdpPort";

/// `NodeInspectorCDP` (CDP) default port owned by Water/Harness.
pub const NodeInspectorCDP_DefaultPort:u16 = 9229;

/// `NodeInspectorCDP` default loopback host.
pub const NodeInspectorCDP_DefaultHost:&str = "127.0.0.1";

/// `NodeInspectorCDP` default loopback address (`host:port`).
pub const NodeInspectorCDP_DefaultAddress:&str = "127.0.0.1:9229";

/// `NodeInspectorCDP` loopback IPv6 address (`[::1]:port`).
pub const NodeInspectorCDP_LoopbackV6Address:&str = "[::1]:9229";

/// `NodeInspectorCDP` primary environment override.
pub const NodeInspectorCDP_EnvironmentOverride:&str = "LAND_CDP_PORT";

/// Number of fixed endpoints.
pub const Count:usize = 8;
