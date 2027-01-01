//! # Transport::Type::Default::DetectEnvironment: Struct method

/// Detects the host environment for `Type::Default::TypeDefault`.
impl TypeDefault {
	/// Detects the current environment information.
	pub fn DetectEnvironment() -> Info::EnvironmentInfo {
		let CurrentPlatform = Platform::EnvironmentPlatformEnum::Current();

		let Environment = Info::EnvironmentInfo {
			BrowserCapabilities: None,

			IsDesktop: !cfg!(target_arch = "wasm32"),

			IsWeb: false,

			Platform: CurrentPlatform,
		};

		#[cfg(target_arch = "wasm32")]
		{
			Info::EnvironmentInfo {
				BrowserCapabilities:Some(BrowserCapabilities::EnvironmentBrowserCapabilities::default()),

				IsDesktop:false,

				IsWeb:true,
				..Environment
			}
		}

		#[cfg(not(target_arch = "wasm32"))]
		{
			Environment
		}
	}
}

use crate::Transport::{
	Environment::{BrowserCapabilities, Info, Platform},
	Type::{Detector, Detector::TypeDetector as _, TransportMessageEnum},
};
use super::TypeDefault;
