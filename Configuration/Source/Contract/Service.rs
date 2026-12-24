//! # Library::Contract::Service: service contracts
//!
//! Router for the service children; each child owns its contract.

/// Authentication provider registration and session lifecycle contract.
#[path = "Authentication.rs"]
pub mod Authentication;

/// Chat participant and chat session provider contract.
#[path = "Chat.rs"]
pub mod Chat;

/// Command registration, execution, and lifecycle management service.
#[path = "Command.rs"]
pub mod Command;

/// Comment controller and comment thread contract.
#[path = "Comments.rs"]
pub mod Comments;

/// Application configuration (get, inspect, update) service contract.
#[path = "Configuration.rs"]
pub mod Configuration;

/// Extension management service (install, uninstall, query extensions).
#[path = "ExtensionManagement.rs"]
pub mod ExtensionManagement;
