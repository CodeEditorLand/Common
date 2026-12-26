//! # Probe::Diagnostics::Preview::Variables: Every diagnostics/debug environment-variable name in one table

/// Every diagnostics/debug environment-variable name in one table.
pub const Const:&[&str] = &[
	super::super::Disable::Variable_Disable::Const,

	super::super::Disable::Variable_DisableUIFixes::Const,

	super::super::Disable::Variable_Inspect::Const,

	super::super::Trace::Variable_Trace::Const,

	super::super::Trace::Variable_Record::Const,

	super::super::Trace::Variable_Smoke::Const,

	super::super::Trace::Variable_DebugLog::Const,

	super::Variable_ResearchPreview::Const,

	super::Variable_RUST_LOG::Const,
];
