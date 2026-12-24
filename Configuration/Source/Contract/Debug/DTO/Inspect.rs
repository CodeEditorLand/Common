//! # Debug::DTO::Inspect: debug stack-frame, thread, scope and variable DTOs

/// One debug stack frame.
#[path = "Inspect/DebugStackFrame.rs"]
pub mod DebugStackFrame;

/// One debug thread.
#[path = "Inspect/DebugThread.rs"]
pub mod DebugThread;

/// One debug scope.
#[path = "Inspect/DebugScope.rs"]
pub mod DebugScope;

/// One debug variable.
#[path = "Inspect/DebugVariable.rs"]
pub mod DebugVariable;
