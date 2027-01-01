//! # LanguageModel: the language-model, tool and embedding wire DTO module
//!
//! ## Contract
//!
//! - Declares only the language-model DTO module
//!   (`Workbench/LanguageModel/DTO`). The `lm` capability surface is not a
//!   parallel Rust trait: every typed boundary member is a
//!   `Common::Surface::Descriptor::Struct` row derived from upstream VS Code
//!   facts (`VSCodeDTSSurface` for `vscode.lm` and `MainThreadProtocol` for the
//!   stock `MainThreadLanguageModels`/
//!   `MainThreadLanguageModelTools`/`MainThreadEmbeddings` raw-relay rows).
//! - `MUST` keep the DTOs as serializable wire shapes shared by Mountain and
//!   the sidecars.
//! - `MUST` keep the provider-registration contract typed:
//!   `Common::Generated::ProviderRegistration` (`Family::Chat`) owns provider
//!   keys and the broker; provider callbacks are the generated reverse routes
//!   `ExtHostChatProvider$*` (`ExtHostLanguageModelsShape`),
//!   `ExtHostLanguageModelTools$*`, `ExtHostEmbeddings$*` and
//!   `ExtHostAiEmbeddingVector$*`; model providers are contributed by installed
//!   extensions and may call any configured model endpoint. Mountain keeps only
//!   the shared typed helper state in
//!   `ApplicationState.Feature.MainThread.LanguageModels` (provider, model,
//!   tool, embedding and settings-search registries) and its remaining senders
//!   (authentication-access list, model-set refresh and AI settings search); it
//!   serves no model backend and no `lm` wire method of its own.
//! - `MUST` keep the out-of-box model-endpoint contract typed:
//!   `Chat/ModelEndpoint` (`Endpoint`, `Message`, `Request`, `Response`) owns
//!   the OpenAI-compatible endpoint, request and response shapes and the `land`
//!   vendor identity; the Mountain `languageModelEndpoint` host channel
//!   (`describe`/`complete`) resolves the endpoint named by the host
//!   environment and performs the completion over the shared outbound client,
//!   and the Cocoon `Bridge/ModelProvider` contract maps the stock
//!   `LanguageModelChatProvider` callbacks onto that wire. Copilot stays
//!   withheld.
//!
//! ## Limits
//!
//! - No environment provider implements an `lm` contract in Land: the extension
//!   host's language-model flows are owned by the stock renderer's
//!   `MainThreadLanguageModels`/`MainThreadLanguageModelTools`/
//!   `MainThreadEmbeddings` customers (Cocoon raw-relays to the stock
//!   workbench); Land ships no default model, vendor, credential or token
//!   accounting. The out-of-box provider reaches a model only through the
//!   `Chat/ModelEndpoint` contract and the Mountain `languageModelEndpoint`
//!   host channel (`describe`/`complete`) when the host environment names an
//!   OpenAI-compatible endpoint; the stock workbench's provider activation
//!   keeps the honest unavailable state when no provider contributes a model.
//! - Does not call a model vendor directly or own token accounting: the stock
//!   workbench and the registered extension providers own model execution.
//! - Does not validate tool schemas or MCP server definitions.

/// Data transfer objects for the language-model surface.
pub mod DTO;
