//! # Terminal: the integrated-terminal service contract
//!
//! ## Contract
//!
//! - Declares `Create`, `Provider` and `ShellIntegration`: `Create::Fn` builds
//!   the effect that requests a new terminal, `Provider::TerminalProviderTrait`
//!   is the host capability that performs terminal operations and
//!   `ShellIntegration::TerminalShellIntegrationTrait` is the shell-integration
//!   contract.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Terminal::Provider` and
//!   `Terminal::Create` own their contracts and refusals.
//!
//! Schema index: `Terminal` declares the `Terminal` namespace and its children.

/// Effect constructor for creating a new terminal.
pub mod Create;

/// Trait for creating and managing terminal instances.
pub mod Provider;

/// Shell-integration state and command execution contract.
pub mod ShellIntegration;
