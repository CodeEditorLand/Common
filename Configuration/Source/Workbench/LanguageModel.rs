//! # LanguageModel: the language-model, tool and embedding wire DTO module
//!
//! ## Contract
//!
//! - Declares only the language-model DTO module (`Workbench/LanguageModel/DTO`).
//!   The `lm` capability surface is not a parallel Rust trait: every typed
//!   boundary member is a `Common::Surface::Descriptor::Struct` row derived
//!   from upstream VS Code facts (`VSCodeDTSSurface` for `vscode.lm` and
//!   `MainThreadProtocol` for the stock `MainThreadLanguageModels`/
//!   `MainThreadLanguageModelTools`/`MainThreadEmbeddings` raw-relay rows).
//! - `MUST` keep the DTOs as serializable wire shapes shared by Mountain and
//!   the sidecars.
//!
//! ## Limits
//!
//! - No environment provider implements an `lm` contract in Land: the extension
//!   host's language-model flows are owned by the stock renderer's
//!   `MainThreadLanguageModels`/`MainThreadLanguageModelTools`/
//!   `MainThreadEmbeddings` customers (Cocoon raw-relays to the stock
//!   workbench); Land ships no model backend.
//! - Does not call a model vendor directly or own token accounting: the host
//!   and the registered providers own model execution.
//! - Does not validate tool schemas or MCP server definitions.

/// Data transfer objects for the language-model surface.
pub mod DTO;