//! # IPC::TypeScriptRegistry::Compare::Drift: why a mirror and its declaration disagree

/// Why a mirror and its declaration disagree.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Struct {

	/// Variants the Rust table declares that the mirror lacks.
	pub OnlyInRust:Vec<String>,

	/// Mirror properties the Rust table does not declare.
	pub OnlyInTypeScript:Vec<String>,

	/// Properties present on both sides with different wire strings, or
	/// declared twice on one side: `(Property, Rust, TypeScript)`.
	pub Mismatched:Vec<(String, String, String)>,
}
