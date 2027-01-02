//! # Common::Terminal::Table::Persistence::PersistenceOfKey: looks up a persistence row by setting key

/// Looks up a persistence row by setting key.
pub fn Fn(Key: &str) -> Option<&'static super::super::super::Persistence::Row> {
	super::Rows::Const.iter().find(|Each| {
		!Each.Key.is_empty() && Each.Key == Key
	})
}
