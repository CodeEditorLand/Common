//! # Transport::Environment::Info: the host environment
//!
//! ## Contract
//!
//! - `EnvironmentInfo` records `Platform`, `IsWeb`, `IsDesktop` and optional
//!   `BrowserCapabilities`; `New(Platform, IsWeb, IsDesktop,
//!   BrowserCapabilities)` builds it.
//!
//! ## Limits
//!
//! - Does not detect the environment; the caller supplies the fields.

/// Environment information for transport selection.
#[derive(Debug, Clone)]
pub struct EnvironmentInfo {
	/// Operating system platform
	pub Platform: Platform::EnvironmentPlatformEnum,

	/// Whether running in a web browser
	pub IsWeb: bool,

	/// Whether running as a desktop application
	pub IsDesktop: bool,

	/// Browser capability information (if in browser)
	pub BrowserCapabilities:
		Option<BrowserCapabilities::EnvironmentBrowserCapabilities>,
}

mod New;

use crate::Transport::Environment::{BrowserCapabilities, Platform};
