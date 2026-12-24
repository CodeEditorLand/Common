//! # Authentication::DTO::Session: authentication session, option and change-event DTOs

/// One authentication session.
pub mod AuthenticationSession;

/// Options for requesting a session.
pub mod AuthenticationSessionOptions;

/// The sessions added, removed and changed by one authentication event.
pub mod AuthenticationSessionChangeEvent;
