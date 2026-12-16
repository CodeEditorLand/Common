//! # Transport::Strategy::Capabilities: what a transport can do
//!
//! Exports: `Struct`.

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
			MaximumMessageSize:1024 * 1024, // 1MB

			SupportsRequestResponse:true,

			SupportsServerStreaming:false,

			SupportsClientStreaming:false,

			SupportsBidirectionalStreaming:false,

			SupportsNotifications:true,

			MaximumConcurrent:100,

			RequiresNetwork:false,

			SupportsEncryption:false,

			SupportsCompression:false,
		}
	}
}
