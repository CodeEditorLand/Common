//! # Probe::ExtensionScan::Deny: extension directory deny and test-only tables

/// Top-level directory names never treated as extensions.
pub mod DenyList;

/// Extensions that only serve the upstream VS Code test harness.
pub mod TestOnlyExtensions;
