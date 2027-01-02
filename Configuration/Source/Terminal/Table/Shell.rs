//! # Common::Terminal::Table::Shell: shell-family rows and lookups

/// the 21 upstream shell families
pub mod Rows;

/// looks up a shell row by canonical `ID`
pub mod ShellOfID;

/// looks up a shell row by a lowercase profile-name alias
pub mod ShellOfAlias;
