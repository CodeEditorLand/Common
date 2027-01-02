//! # Common::Terminal::Table::Shell::ShellOfAlias: looks up a shell row by a lowercase profile-name alias

/// Looks up a shell row by a lowercase profile-name alias.
pub fn Fn(Alias: &str) -> Option<&'static super::super::super::Shell::Row> {
	super::Rows::Const.iter().find(|Each| Each.Aliases.contains(&Alias))
}
