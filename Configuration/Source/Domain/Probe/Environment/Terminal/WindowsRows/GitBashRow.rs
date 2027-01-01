//! # Probe::Terminal::WindowsRows::GitBashRow: System Git Bash profile row

/// System Git Bash profile row.
pub const Const:super::super::super::WindowsShape::WindowsShell::WindowsShapeWindowsShell =
	super::super::super::WindowsShape::WindowsShell::WindowsShapeWindowsShell {

		Name:super::super::super::WindowsNames::GitBash::Const,

		Root:super::super::super::WindowsShape::WindowsRoot::WindowsShapeWindowsRoot::ProgramFiles,

		Path:"\\Git\\bin\\bash.exe",

		Args:&["--login", "-i"],
	};
