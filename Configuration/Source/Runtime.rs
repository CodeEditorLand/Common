//! # Library::Runtime: crate runtime contracts, build metadata, gates and shared types

/// The Common Element's Composite assembly declaration.
pub mod Assembly;

/// The product-plane boundary gate.
pub mod Boundary;

/// Bundler-facing build metadata (the shared define vocabulary).
pub mod Build;

/// Declarative effect namespace (`Action`, `Execute`, `RunTime`).
pub mod Effect;

/// Capability-provider trait (dependency injection root).
pub mod Environment;

/// Domain-specific error types (`Error::Common::Enum`) with structured context.
pub mod Error;

/// Shared serialization helpers used across the crate.
pub mod Utility;

/// Common's custom export dialect.
pub mod Export;

/// Compile-time location of the Common crate (`Root`, `Source`).
pub mod Home;

/// The single surface identity and path owner (id grammar, tree roots).
pub mod Surface;

// --- Workspace Edit DTO ---
/// A serializable batch of changes across the workspace.
pub mod DTO;
