//! # Transport::Environment::Info::New: Struct method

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

use crate::Transport::Environment::{BrowserCapabilities, Platform};

use super::Struct;
