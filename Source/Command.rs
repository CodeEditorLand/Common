//! # Command Service
//!
//! Defines the abstract contract for the Command service: the `Executor` trait
//! and the `Action::Struct` constructors for every command-related operation.
//!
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
