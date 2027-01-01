//! # Probe::Terminal::WindowsShape::WindowsShell: One Windows terminal profile row

/// One Windows terminal profile row.
#[derive(Debug, Clone, Copy)]
pub struct WindowsShapeWindowsShell {
	/// Profile display name.
	pub Name: &'static str,

	/// Environment root the path is joined to, or `Absolute`.
	pub Root: super::WindowsRoot::WindowsShapeWindowsRoot,

	/// Path suffix joined to the root, or the absolute path.
	pub Path: &'static str,

	/// Arguments passed to the shell.
	pub Args: &'static [&'static str],
}
