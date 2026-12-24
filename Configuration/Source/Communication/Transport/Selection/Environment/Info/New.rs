//! # Transport::Environment::Info::New: Struct method

use crate::Transport::Environment::{BrowserCapabilities, Platform};

use super::Struct;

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
