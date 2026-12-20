//! # Transport::Environment::Info: the host environment
//!
//! ## Contract
//!
//! - `Struct` records `Platform`, `IsWeb`, `IsDesktop` and optional
//!   `BrowserCapabilities`; `New(Platform, IsWeb, IsDesktop,
//!   BrowserCapabilities)` builds it.
//!
//! ## Limits
//!
//! - Does not detect the environment; the caller supplies the fields.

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
		Self { BrowserCapabilities, IsDesktop, IsWeb, Platform }
	}
}
