//! # Chat::ModelEndpoint: the Land out-of-box OpenAI-compatible model-endpoint contract
//!
//! ## Contract
//!
//! - `Endpoint::ModelEndpoint` and `Endpoint::Resolve`: one resolved
//!   OpenAI-compatible model endpoint (normalized HTTP(S) base URL, model
//!   identifier, optional bearer credential, family/version and token
//!   bounds), plus `Endpoint::Vendor`, the vendor identifier the first-party
//!   Land provider registers under.
//! - `Message::ModelEndpointMessage` and `Message::ModelEndpointRole`: one
//!   chat-completion message and its closed role set.
//! - `Request::ModelEndpointRequest`: one chat-completions request with the
//!   OpenAI-compatible JSON body it builds.
//! - `Response::ModelEndpointResponse`: the parsed chat-completions response
//!   (text content, finish reason, token usage).
//! - The out-of-box provider contract: the stock workbench's `vscode.lm`
//!   provider registry (`registerLanguageModelChatProvider`) is the semantic
//!   owner; a first-party provider lists the model
//!   `Endpoint::Information` describes and sends the chat request
//!   `Request::Body` builds to `Endpoint::CompletionsURL`, through the
//!   shared Mountain `languageModelEndpoint` host channel. Any
//!   OpenAI-compatible endpoint (vLLM, llama.cpp server, a hosted
//!   completions API) is configured through the host environment; no
//!   default endpoint, key or model ships.
//! - `MUST` keep this contract pure `std` + `serde_json`: no transport, no
//!   environment read, no credential storage.
//!
//! ## Limits
//!
//! - One-shot text completions only: no streaming, tool calls, image input
//!   or embeddings; the endpoint's typed capabilities row reports
//!   `imageInput: false` and `toolCalling: false`.
//! - No pricing or `configurationSchema` row and no model-list refresh event
//!   on the host side: the Cocoon provider contract exposes
//!   `onDidChangeLanguageModelChatInformation` locally, and the host
//!   `languageModelEndpoint` channel is polled by `describe`.
//! - Does not perform any HTTP call: the Mountain `LanguageModelEndpoint`
//!   host owner owns the transport over the shared outbound client.
//! - An unconfigured endpoint leaves the stock workbench's honest
//!   unavailable state: no fabricated model, participant or empty session.

/// Resolved endpoint configuration and model information.
#[path = "ModelEndpoint/Endpoint.rs"]
pub mod Endpoint;

/// One chat-completion message and role.
#[path = "ModelEndpoint/Message.rs"]
pub mod Message;

/// One chat-completions request and the OpenAI-compatible JSON body it builds.
#[path = "ModelEndpoint/Request.rs"]
pub mod Request;

/// The parsed chat-completions response.
#[path = "ModelEndpoint/Response.rs"]
pub mod Response;
