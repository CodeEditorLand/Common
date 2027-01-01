//! # Common::Endpoint::Row: one fixed endpoint declaration
//!
//! ## Contract
//!
//! - `Struct`: `Service` (stable identifier), `DefaultPort`, the default
//!   loopback `Host`, the primary `EnvironmentOverride`, additional `Aliases`,
//!   `Protocol` and `Owner`.
//!
//! ## Limits
//!
//! - Static string slices only: the table is compile-time data.

/// One fixed network endpoint.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Row {
	/// Stable service identifier.
	pub Service: &'static str,

	/// Default loopback port (`1..=65535`).
	pub DefaultPort: u16,

	/// Default loopback host (`127.0.0.1` or `[::1]`).
	pub Host: &'static str,

	/// Primary environment variable overriding the port.
	pub EnvironmentOverride: &'static str,

	/// Additional environment spellings of the same override.
	pub Aliases: &'static [&'static str],

	/// Wire protocol (`gRPC`, `TCP`, `CDP`, ...).
	pub Protocol: &'static str,

	/// Owning Element or probe.
	pub Owner: &'static str,
}
