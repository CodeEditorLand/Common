//! # Common::Terminal::Table::OSC::OSCOfSymbol: looks up an OSC row by symbol

/// Looks up an OSC row by symbol.
pub fn Fn(Symbol: &str) -> Option<&'static super::super::super::OSC::Row> {
	super::Rows::Const.iter().find(|Each| Each.Symbol == Symbol)
}
