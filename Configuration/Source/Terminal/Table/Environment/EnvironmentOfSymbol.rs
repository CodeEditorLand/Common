//! # Common::Terminal::Table::Environment::EnvironmentOfSymbol: looks up an environment row by symbol

/// Looks up an environment row by symbol.
pub fn Fn(
	Symbol: &str,
) -> Option<&'static super::super::super::Environment::Row> {
	super::Rows::Const.iter().find(|Each| Each.Symbol == Symbol)
}
