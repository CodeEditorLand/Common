//! # Library::Services::Project: workspace-facing service contracts

/// Source control management provider contract.
pub mod SourceControlManagement;

/// Persistent key-value storage service contract.
pub mod Storage;

/// Workspace synchronization provider contract.
pub mod Synchronization;

/// Task provider registration and task execution contract.
pub mod Tasks;

/// Workspace provider (folders, edits, trust, file opening).
pub mod Workspace;
