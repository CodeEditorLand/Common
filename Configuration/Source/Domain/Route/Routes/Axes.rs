//! # Route::Routes::Axes: typed route axes beyond the five dimensions

/// Typed route axes beyond the five dimensions (multi-host/window/workspace and
/// offline).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Struct {
	/// Host multiplicity label (`""` or `"Multi"`).
	pub Hosts: &'static str,

	/// Window multiplicity label (`""` or `"Multi"`).
	pub Windows: &'static str,

	/// Workspace multiplicity label (`""` or `"Multi"`).
	pub Workspace: &'static str,

	/// Whether the route runs offline.
	pub Offline: bool,
}

impl Struct {
	/// Empty axes.
	pub const None: Struct =
		Struct { Hosts: "", Windows: "", Workspace: "", Offline: false };

	/// Whether every axis is at its default.
	pub const fn Is_None(self) -> bool {
		self.Hosts.is_empty()
			&& self.Windows.is_empty()
			&& self.Workspace.is_empty()
			&& !self.Offline
	}
}
