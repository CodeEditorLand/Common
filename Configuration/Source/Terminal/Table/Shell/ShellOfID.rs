//! # Common::Terminal::Table::Shell::ShellOfID: looks up a shell row by canonical `ID`

/// Looks up a shell row by canonical `ID`.
pub fn Fn(ID: &str) -> Option<&'static super::super::super::Shell::Row> {
	super::Rows::Const.iter().find(|Each| Each.ID == ID)
}
