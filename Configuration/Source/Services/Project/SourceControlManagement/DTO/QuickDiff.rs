//! # SourceControlManagement::DTO::QuickDiff: quick-diff provider shapes
//!
//! ## Contract
//!
//! - `QuickDiffProvider::QuickDiffQuickDiffProvider`: the descriptor of one
//!   registered quick-diff provider (`Handle`, `SideCarIdentifier`, `Scheme`,
//!   optional `Label`), fields serialised `camelCase`.
//! - `QuickDiffState::QuickDiffQuickDiffState`: one quick-diff result
//!   (`ModifiedURI`, optional `OriginalURI`, opaque `Changes`), fields
//!   serialised `camelCase`.
//! - `MUST` keep `Changes` as opaque values because each edit kind has its own
//!   shape (mechanism: `Vec<Value>` field).
//!
//! ## Limits
//!
//! - Does not compute the diff or read the original resource: the provider
//!   implementation owns both.

/// One registered quick-diff provider.
pub mod QuickDiffProvider;

/// One quick-diff result.
pub mod QuickDiffState;
