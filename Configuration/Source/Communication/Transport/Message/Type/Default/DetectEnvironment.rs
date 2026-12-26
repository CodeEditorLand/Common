//! # Transport::Type::Default::DetectEnvironment: Struct method

/// Detects the host environment for `Type::Default::Struct`.
impl Struct {

	/// Detects the current environment information.
	pub fn DetectEnvironment() -> Info::Struct {
		let CurrentPlatform = Platform::Enum::Current();

		let Environment = Info::Struct {
			BrowserCapabilities:None,

			IsDesktop:!cfg!(target_arch = "wasm32"),

			IsWeb:false,

			Platform:CurrentPlatform,
		};

		#[cfg(target_arch = "wasm32")]
		{
			Info::Struct {
				BrowserCapabilities:Some(BrowserCapabilities::Struct::default()),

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
	Type::{Detector, Detector::Trait as _, Enum},
};

use super::Struct;
