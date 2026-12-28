//! # Probe::Terminal::WindowsRows::GitBashRow: System Git Bash profile row

/// System Git Bash profile row.
pub const Const:super::super::super::WindowsShape::WindowsShell::Struct =
	super::super::super::WindowsShape::WindowsShell::Struct {

		Name:super::super::super::WindowsNames::GitBash::Const,

		Root:super::super::super::WindowsShape::WindowsRoot::Enum::ProgramFiles,

		Path:"\\Git\\bin\\bash.exe",

		Args:&["--login", "-i"],
	};
