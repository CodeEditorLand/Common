//! # Debug::DTO::Session: debug session and console DTOs

/// When a debug configuration provider is invoked.
#[path = "Session/DebugConfigurationProviderTriggerKind.rs"]
pub mod DebugConfigurationProviderTriggerKind;

/// One running debug session.
#[path = "Session/DebugSession.rs"]
pub mod DebugSession;

/// A custom debug session event.
#[path = "Session/DebugSessionCustomEvent.rs"]
pub mod DebugSessionCustomEvent;

/// Options for starting one debug session.
#[path = "Session/DebugSessionOptions.rs"]
pub mod DebugSessionOptions;

/// One debug-console message.
#[path = "Session/DebugConsoleMessage.rs"]
pub mod DebugConsoleMessage;
