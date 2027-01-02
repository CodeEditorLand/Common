//! # Common::Terminal::Table::OSC: OSC handler rows and lookups

/// the upstream OSC shell-integration sequences
pub mod Rows;

/// looks up an OSC row by `Ps` and either upstream or Land code
pub mod OSCOf;

/// looks up an OSC row by symbol
pub mod OSCOfSymbol;
