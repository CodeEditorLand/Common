//! # Transport::Environment::Info::New: Struct method

impl EnvironmentInfo {
	/// Creates a new environment info.
	pub fn New(
		Platform: Platform::EnvironmentPlatformEnum,

		IsWeb: bool,

		IsDesktop: bool,

		BrowserCapabilities: Option<
			BrowserCapabilities::EnvironmentBrowserCapabilities,
		>,
	) -> Self {
		Self { BrowserCapabilities, IsDesktop, IsWeb, Platform }
	}
}

use crate::Transport::Environment::{BrowserCapabilities, Platform};
use super::EnvironmentInfo;
