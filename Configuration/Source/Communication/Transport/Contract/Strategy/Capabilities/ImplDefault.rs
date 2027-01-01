//! # Transport::Strategy::Capabilities::Default: Struct implementation

impl Default for StrategyCapabilities {
	fn default() -> Self {
		Self {
			MaximumConcurrent: 100,

			MaximumMessageSize: 1024 * 1024,

			RequiresNetwork: false,

			SupportsBidirectionalStreaming: false,

			SupportsClientStreaming: false,

			SupportsCompression: false,

			SupportsEncryption: false,

			SupportsNotifications: true,

			SupportsRequestResponse: true,

			SupportsServerStreaming: false,
		}
	}
}

use super::StrategyCapabilities;
