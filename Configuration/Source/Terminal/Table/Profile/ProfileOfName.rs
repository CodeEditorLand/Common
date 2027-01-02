//! # Common::Terminal::Table::Profile::ProfileOfName: looks up a profile row by name

/// Looks up a profile row by name.
pub fn Fn(Name: &str) -> Option<&'static super::super::super::Profile::Row> {
	super::Rows::Const.iter().find(|Each| Each.Name == Name)
}
