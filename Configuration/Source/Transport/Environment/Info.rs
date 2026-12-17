//! # Transport::Environment::EnvironmentInfo: the host environment
//!
//! ## What this is
//!
//! The host environment record for transport selection: platform, web/desktop
//! flags and optional browser capabilities, with a `New` constructor.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a plain data struct; the selection strategy
//!   owns environment checks.

use super::{BrowserCapabilities, Platform};

/// Environment information for transport selection.
#[derive(Debug, Clone)]
pub struct Struct {
	/// Operating system platform
	pub Platform:Platform::Enum,

	/// Whether running in a web browser
	pub IsWeb:bool,

	/// Whether running as a desktop application
	pub IsDesktop:bool,

	/// Browser capability information (if in browser)
	pub BrowserCapabilities:Option<BrowserCapabilities::Struct>,
}

impl Struct {
	/// Creates a new environment info.
	pub fn New(
		Platform:Platform::Enum,

		IsWeb:bool,

		IsDesktop:bool,

		BrowserCapabilities:Option<BrowserCapabilities::Struct>,
	) -> Self {
		Self { Platform, IsWeb, IsDesktop, BrowserCapabilities }
	}
}
