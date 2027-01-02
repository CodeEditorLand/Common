//! # Route::Routes::PresetRow: one resolved preset row

/// One resolved preset row (name, dimensions and axes).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Struct {
	/// Preset name.
	pub Name: &'static str,

	/// Shell dimension.
	pub Shell: &'static str,

	/// Workbench dimension.
	pub Workbench: &'static str,

	/// Extension-host dimension.
	pub ExtensionHost: &'static str,

	/// Transport dimension.
	pub Transport: &'static str,

	/// Rest/Sky compile flavours.
	pub Compile: Vec<&'static str>,

	/// Typed route axes.
	pub Axes: super::Axes::Struct,
}
