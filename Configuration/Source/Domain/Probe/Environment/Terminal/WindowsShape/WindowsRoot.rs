//! # Probe::Terminal::WindowsShape::WindowsRoot: How a Windows shell row's path is anchored

/// How a Windows shell row's path is anchored.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WindowsShapeWindowsRoot {

	/// `%SystemRoot%`.
	SystemRoot,

	/// `%ProgramFiles%`.
	ProgramFiles,

	/// `%LOCALAPPDATA%`.
	LocalAppData,

	/// Absolute path, no environment root.
	Absolute,
}
