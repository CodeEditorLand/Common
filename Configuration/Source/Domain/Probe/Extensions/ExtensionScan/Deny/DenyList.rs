//! # Probe::ExtensionScan::Deny::DenyList: Top-level directory names never treated as extensions

/// Top-level directory names never treated as extensions.
pub const Const: &[&str] =
	&["types", "out", "node_modules", "test", ".vscode-test", ".git"];
