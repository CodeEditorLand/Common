//! # Probe::Terminal::WindowsRows::GitBashUserRow: User Git Bash profile row

/// User Git Bash profile row.
pub const Const:super::super::super::WindowsShape::WindowsShell::WindowsShapeWindowsShell =
	super::super::super::WindowsShape::WindowsShell::WindowsShapeWindowsShell {

		Name:super::super::super::WindowsNames::GitBashUser::Const,

		Root:super::super::super::WindowsShape::WindowsRoot::WindowsShapeWindowsRoot::LocalAppData,

		Path:"\\Programs\\Git\\bin\\bash.exe",

		Args:&["--login", "-i"],
	};
