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
//! - `MUST` keep the provider-registration contract typed:
//!   `Common::Generated::ProviderRegistration` (`Family::Chat`) owns provider
//!   keys and the broker; provider callbacks are the generated reverse routes
//!   `ExtHostChatProvider$*` (`ExtHostLanguageModelsShape`),
//!   `ExtHostLanguageModelTools$*`, `ExtHostEmbeddings$*` and
//!   `ExtHostAiEmbeddingVector$*`; model providers are contributed by installed
//!   extensions and may call any configured model endpoint. Mountain keeps
//!   only the shared typed helper state in
//!   `ApplicationState.Feature.MainThread.LanguageModels` (provider, model,
//!   tool, embedding and settings-search registries) and its remaining
//!   senders (authentication-access list, model-set refresh and AI settings
//!   search); it serves no model backend and no `lm` wire method of its own.
//!
//! ## Limits
//!
//! - No environment provider implements an `lm` contract in Land: the extension
//!   host's language-model flows are owned by the stock renderer's
//!   `MainThreadLanguageModels`/`MainThreadLanguageModelTools`/
//!   `MainThreadEmbeddings` customers (Cocoon raw-relays to the stock
//!   workbench); Land ships no model backend, vendor, credential or token
//!   accounting. The stock workbench's provider activation keeps the honest
//!   unavailable state when no extension contributes a provider.
//! - Does not call a model vendor directly or own token accounting: the stock
//!   workbench and the registered extension providers own model execution.
//! - Does not validate tool schemas or MCP server definitions.

/// Data transfer objects for the language-model surface.
pub mod DTO;