//! # IPC::Channel::Route::Tier: prefixes whose IPC family is governed by a tier capability

/// Prefixes whose IPC family is governed by a tier capability
/// (`Tier<Capability>`): the Wind mirror projects this to
/// `ChannelRouteTier` so the renderer's prefix → tier table is derived
/// from the same rows the Mountain dispatcher gates on.
// Generated from Common::IPC::Descriptor::Table::Routes() by Maintain Codegen Sync; do not edit rows by hand.
pub const Const: &[(&str, &str)] = &[
	("auth", "Auth"),
	("debug", "Debug"),
	("encryption", "Encryption"),
	("extensionHostStarter", "Debug"),
	("extensionhostdebugservice", "Debug"),
	("file", "FileSystem"),
	("git", "SCM"),
	("language", "LanguageFeatures"),
	("languages", "LanguageFeatures"),
	("localPty", "Terminal"),
	("model", "Model"),
	("nativeHost", "NativeHost"),
	("output", "OutputChannel"),
	("search", "Search"),
	("secrets", "Storage"),
	("storage", "Storage"),
	("tasks", "Tasks"),
	("terminal", "Terminal"),
	("textFile", "Model"),
	("tree", "TreeView"),
];
