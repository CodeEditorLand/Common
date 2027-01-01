//! # Common::ObjectOwnership::Family: the closed per-object ownership family vocabulary
//!
//! ## Contract
//!
//! - `Enum`: the owned object families: `StatusItem`, `SCMProvider`, `Command`,
//!   `Webview`, `Terminal`, `Test`, `Debug`, `LanguageProvider`, `Diagnostic`,
//!   `Decoration`, `Task`, `Comment`, `Notebook` and `Chat`.
//! - `As_Str()` returns the stable kebab slug used in registry keys and DOM
//!   prefixes (`status-item`, `scm-provider`, `command`, `webview`, `terminal`,
//!   `test`, `debug`, `language-provider`, `diagnostic`, `decoration`, `task`,
//!   `comment`, `notebook`, `chat`).
//! - `From_Str(Slug)` resolves a slug to its family.
//! - `ALL` lists every family in table order.
//!
//! ## Limits
//!
//! - The family vocabulary is compile-time data; runtime registrations live in
//!   `Hosted::Object::Registry::Registry`.

use std::fmt::{Display, Formatter, Result as Format_Result};

// One owned object family.
Carrier::Define_Closed_Enum!(
	ObjectOwnershipFamilyEnumType,
	Labels = [
		"status-item",
		"scm-provider",
		"command",
		"webview",
		"terminal",
		"test",
		"debug",
		"language-provider",
		"diagnostic",
		"decoration",
		"task",
		"comment",
		"notebook",
		"chat"
	],
	StatusItem,
	SCMProvider,
	Command,
	Webview,
	Terminal,
	Test,
	Debug,
	LanguageProvider,
	Diagnostic,
	Decoration,
	Task,
	Comment,
	Notebook,
	Chat
);

impl Display for ObjectOwnershipFamilyEnumType {
	fn fmt(&self, Output: &mut Formatter<'_>) -> Format_Result {
		Output.write_str(self.As_Str())
	}
}
