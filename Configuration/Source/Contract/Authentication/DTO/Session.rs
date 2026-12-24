//! # Authentication::DTO::Session: authentication session, option and change-event DTOs

/// One authentication session.
#[path = "Session/AuthenticationSession.rs"]
pub mod AuthenticationSession;

/// Options for requesting a session.
#[path = "Session/AuthenticationSessionOptions.rs"]
pub mod AuthenticationSessionOptions;

/// The sessions added, removed and changed by one authentication event.
#[path = "Session/AuthenticationSessionChangeEvent.rs"]
pub mod AuthenticationSessionChangeEvent;
