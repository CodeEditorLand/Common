//! # Common::ObjectOwnership::Family: the closed per-object ownership family vocabulary
//!
//! ## Contract
//!
//! - `Enum`: the eight owned object families: `StatusItem`, `SCMProvider`,
//!   `Command`, `Webview`, `Terminal`, `Test`, `Debug` and `LanguageProvider`.
//! - `As_Str()` returns the stable kebab slug used in registry keys and DOM
//!   prefixes (`status-item`, `scm-provider`, `command`, `webview`, `terminal`,
//!   `test`, `debug`, `language-provider`).
//! - `From_Str(Slug)` resolves a slug to its family.
//! - `ALL` lists every family in table order.
//!
//! ## Limits
//!
//! - The family vocabulary is compile-time data; runtime registrations live in
//!   `Hosted::Object::Registry::Registry`.

use std::fmt::{Display, Formatter, Result as Format_Result};

/// One owned object family.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Enum {

	/// Status bar entry or transient message id.
	StatusItem,

	/// Source-control-management provider id/handle.
	SCMProvider,

	/// Command id.
	Command,

	/// Webview panel or view handle.
	Webview,

	/// Terminal instance id.
	Terminal,

	/// Test controller, run or followup-provider handle.
	Test,

	/// Debug session, adapter, provider or breakpoint handle.
	Debug,

	/// Language provider handle.
	LanguageProvider,
}

impl Enum {

	/// Every family in table order.
	pub const ALL:&[Enum] = &[
		Enum::StatusItem,

		Enum::SCMProvider,

		Enum::Command,

		Enum::Webview,

		Enum::Terminal,

		Enum::Test,

		Enum::Debug,

		Enum::LanguageProvider,
	];

	/// Stable kebab slug used in registry keys and DOM prefixes.
	pub const fn As_Str(self) -> &'static str {
		match self {
			Self::StatusItem => "status-item",

			Self::SCMProvider => "scm-provider",

			Self::Command => "command",

			Self::Webview => "webview",

			Self::Terminal => "terminal",

			Self::Test => "test",

			Self::Debug => "debug",

			Self::LanguageProvider => "language-provider",
		}
	}

	/// Resolves a stable slug to its family.
	pub fn From_Str(Slug:&str) -> Option<Self> {
		Self::ALL.iter().copied().find(|Each| Each.As_Str() == Slug)
	}
}

impl Display for Enum {

	fn fmt(&self, Output:&mut Formatter<'_>) -> Format_Result {
		Output.write_str(self.As_Str())
	}
}
