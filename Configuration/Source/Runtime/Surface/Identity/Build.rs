//! # Surface::Identity::Build: canonical surface-id constructors

/// Builds `VSCodeAPI/<namespace>/<member>`.
pub mod VSCodeAPI;

/// Builds `ExtHostRPC/<Shape>` or `ExtHostRPC/<Shape>/$<method>`.
pub mod ExtHostRPC;

/// Builds `MainThreadRPC/<Shape>` or `MainThreadRPC/<Shape>/$<method>`.
pub mod MainThreadRPC;

/// Builds `Node/<builtin>`.
pub mod Node;

/// Builds `VSCode/<module-path>/<Symbol>/<member>`.
pub mod VSCode;
