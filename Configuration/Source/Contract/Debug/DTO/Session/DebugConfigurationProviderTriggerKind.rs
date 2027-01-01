//! # Debug::DTO::Session::DebugConfigurationProviderTriggerKind: When a debug configuration provider is invoked

/// When a debug configuration provider is invoked.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum SessionDebugConfigurationProviderTriggerKind {

	/// The provider is asked for initial configurations.
	Initial = 1,

	/// The provider is asked for dynamic configurations.
	Dynamic = 2,
}

use serde::{Deserialize, Serialize};

use serde_json::Value;
