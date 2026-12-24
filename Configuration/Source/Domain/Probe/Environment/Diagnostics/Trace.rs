//! # Probe::Diagnostics::Trace: trace, record, smoke and debug-log variables

/// Dev-log tag selection list.
pub mod Variable_Trace;

/// Session log file sink gate.
pub mod Variable_Record;

/// Route smoke-test gate.
pub mod Variable_Smoke;

/// Force `debug_log!` on.
pub mod Variable_DebugLog;
