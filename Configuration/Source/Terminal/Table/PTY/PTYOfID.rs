//! # Common::Terminal::Table::PTY::PTYOfID: looks up a PTY backend row by id

/// Looks up a PTY backend row by id.
pub fn Fn(ID: &str) -> Option<&'static super::super::super::PTY::Row> {
	super::Rows::Const.iter().find(|Each| Each.ID == ID)
}
