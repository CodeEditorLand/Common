//! # Transport::Strategy::Capabilities: what a transport can do
//!
//! ## What this is
//!
//! The capability and limit record of a transport: maximum message size and
//! concurrency, request-response/streaming/notification support, network
//! requirement, encryption and compression; defaults 1 MB, 100 concurrent,
//! request-response and notifications on.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a plain data struct; the selection strategy
//!   owns matching capabilities to requirements.

/// Transport capabilities and limits.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Struct {
	/// Maximum size of a single message in bytes.
	pub MaximumMessageSize:usize,

	/// Whether the transport supports request-response pattern.
	pub SupportsRequestResponse:bool,

	/// Whether the transport supports server-side streaming.
	pub SupportsServerStreaming:bool,

	/// Whether the transport supports client-side streaming.
	pub SupportsClientStreaming:bool,

	/// Whether the transport supports bidirectional streaming.
	pub SupportsBidirectionalStreaming:bool,

	/// Whether the transport supports broadcast/notifications.
	pub SupportsNotifications:bool,

	/// Estimated maximum concurrent requests/connections.
	pub MaximumConcurrent:usize,

	/// Whether the transport requires network connectivity.
	pub RequiresNetwork:bool,

	/// Whether the transport supports encryption/TLS.
	pub SupportsEncryption:bool,

	/// Whether the transport supports compression.
	pub SupportsCompression:bool,
}

impl Default for Struct {
	fn default() -> Self {
		Self {
			MaximumConcurrent:100, // 1MB

			MaximumMessageSize:1024 * 1024,

			RequiresNetwork:false,

			SupportsBidirectionalStreaming:false,

			SupportsClientStreaming:false,

			SupportsCompression:false,

			SupportsEncryption:false,

			SupportsNotifications:true,

			SupportsRequestResponse:true,

			SupportsServerStreaming:false,
		}
	}
}
