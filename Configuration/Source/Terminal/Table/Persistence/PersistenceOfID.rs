//! # Common::Terminal::Table::Persistence::PersistenceOfID: looks up a persistence row by stable id

/// Looks up a persistence row by stable id.
pub fn Fn(ID: &str) -> Option<&'static super::super::super::Persistence::Row> {
	super::Rows::Const.iter().find(|Each| Each.ID == ID)
}
