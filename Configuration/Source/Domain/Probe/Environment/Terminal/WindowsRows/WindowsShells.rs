//! # Probe::Terminal::WindowsRows::WindowsShells: Every Windows shell profile row, in probe order

/// Every Windows shell profile row, in probe order.
pub const Const:&[super::super::super::WindowsShape::WindowsShell::WindowsShapeWindowsShell] = &[
	super::super::Rows::PowerShellRow::Const,

	super::super::Rows::PowerShell7Row::Const,

	super::super::Rows::CommandPromptRow::Const,

	super::super::Rows::GitBashRow::Const,

	super::super::Rows::GitBashUserRow::Const,

	super::super::Rows::WSLRow::Const,

	super::super::Rows::MSYS2Row::Const,

	super::super::Rows::CygwinRow::Const,
];
