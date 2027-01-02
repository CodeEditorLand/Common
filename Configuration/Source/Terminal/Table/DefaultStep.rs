//! # Common::Terminal::Table::DefaultStep: platform-default step rows and lookups

/// the ordered platform-default resolution steps and their fallback rows
pub mod Rows;

/// returns the ordered non-fallback default steps for `Platform`
pub mod DefaultStepsFor;

/// returns the fallback default step for `Platform`
pub mod FallbackFor;
