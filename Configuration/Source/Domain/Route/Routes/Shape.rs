//! # Route::Routes::Shape: one resolved route shape row

/// One resolved route shape row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Struct {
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
