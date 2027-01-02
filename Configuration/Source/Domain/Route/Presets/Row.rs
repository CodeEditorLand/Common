//! # Route::Presets::Row: one route preset, route alias or extra preset row

/// One route preset, route alias or extra preset row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Struct {
	/// Preset, alias or extra-preset name.
	pub Name: &'static str,

	/// Row kind in the unified table.
	pub Kind: super::Kind::Enum,

	/// Shell dimension (empty for an alias row).
	pub Shell: &'static str,

	/// Workbench dimension (empty for an alias row).
	pub Workbench: &'static str,

	/// Extension-host dimension (empty for an alias row).
	pub ExtensionHost: &'static str,

	/// Transport dimension (empty for an alias row).
	pub Transport: &'static str,

	/// Rest/Sky compile flavours (empty for an alias row).
	pub Compile: &'static [&'static str],

	/// Typed route axes.
	pub Axes: super::super::Routes::Axes::Struct,

	/// Closed route policy.
	pub Policy: super::super::Routes::PolicyKind::Enum,

	/// Canonical numbered route base for an alias row; empty otherwise.
	pub Base: &'static str,

	/// Representative Wind route id for a preset row; empty otherwise.
	pub Representative: &'static str,
}
