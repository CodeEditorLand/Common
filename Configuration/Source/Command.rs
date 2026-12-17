//! # Command Service
//!
//! ## What this is
//!
//! The module interface for the Command service contract: the `Executor`
//! trait and the `Execute`, `GetAll`, `Register` and `Unregister`
//! constructors; it declares the `Command` namespace and its children.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; `Command::Executor`
//!   owns the command contract and its refusals.
//! Schema index: `Command` declares the `Command` namespace and its children.

/// Effect constructor for executing a command by ID.
pub mod Execute;

/// Trait for registering, executing, and managing commands.
pub mod Executor;

/// Effect constructor for retrieving all registered commands.
pub mod GetAll;

/// Effect constructor for registering a new command.
pub mod Register;

/// Effect constructor for unregistering an existing command.
pub mod Unregister;
