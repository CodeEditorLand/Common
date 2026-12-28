//! # Probe::Terminal::WindowsRows::GitBashUserRow: User Git Bash profile row

/// User Git Bash profile row.
pub const Const:super::super::super::WindowsShape::WindowsShell::Struct =
	super::super::super::WindowsShape::WindowsShell::Struct {

		Name:super::super::super::WindowsNames::GitBashUser::Const,

		Root:super::super::super::WindowsShape::WindowsRoot::Enum::LocalAppData,

		Path:"\\Programs\\Git\\bin\\bash.exe",

		Args:&["--login", "-i"],
	};
