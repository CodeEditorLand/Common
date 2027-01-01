//! # Chat::ModelEndpoint::Endpoint: the resolved OpenAI-compatible model endpoint
//!
//! ## Contract
//!
//! - `Vendor`: the vendor identifier the first-party Land provider registers
//!   under (`land`).
//! - `ModelEndpoint`: one resolved model endpoint the out-of-box provider talks
//!   to: the normalized HTTP(S) base URL, the model identifier, the optional
//!   bearer credential, the model family/version metadata and the input/output
//!   token bounds.
//! - `Resolve(...) -> Result<ModelEndpoint, String>`: trims the values, strips
//!   trailing slashes from the base URL, and refuses an empty or non-HTTP(S)
//!   base URL, an empty model identifier, an empty API key and a zero token
//!   bound.
//! - `CompletionsURL(&self) -> String`: `{BaseURL}/chat/completions`, the one
//!   OpenAI-compatible chat-completions path.
//! - `Information(&self) -> Value`: the model picker row the stock workbench
//!   `LanguageModelChatProvider.provideLanguageModelChatInformation` callback
//!   returns (`id`, `name`, `family`, `version`, `tooltip`, `maxInputTokens`,
//!   `maxOutputTokens`, and the typed `capabilities` row
//!   `LanguageModelChatCapabilities`: `imageInput` false, `toolCalling` false
//!   - the shipped contract is text-only one-shot completion).
//! - `Capabilities(&self) -> Value`: the typed stock capabilities row; edits to
//!   it reflect the endpoint's actual contract, never an optimistic claim.
//!
//! ## Limits
//!
//! - Does not read the environment or the workbench settings: the host hands
//!   the values in (`LanguageModelEndpoint::Endpoint::Configured`).
//! - Does not send requests or parse responses: `Request`/`Response` own the
//!   OpenAI-compatible body and the Mountain `Complete` handler owns the
//!   transport.
//! - `APIKey` is never serialized, logged or echoed back.
//! - No pricing or `configurationSchema` row: the shared outbound endpoint
//!   contract has no billing metadata and no per-provider configuration schema;
//!   the provider contract leaves the optional fields absent.
//!
//! Because: one typed endpoint shape is shared by the Mountain host handler
//! and the TS provider contract; nothing can address an endpoint without a
//! validated value.

/// Vendor identifier the first-party Land provider registers under.
pub const Vendor: &str = "land";

/// The model family used when the host names none.
pub const DefaultFamily: &str = "openai-compatible";

/// The model version used when the host names none.
pub const DefaultVersion: &str = "1";

/// The maximum input token bound used when the host names none.
pub const DefaultMaxInputTokens: u32 = 128_000;

/// The maximum output token bound used when the host names none.
pub const DefaultMaxOutputTokens: u32 = 8_192;

/// A resolved OpenAI-compatible model endpoint.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModelEndpoint {
	/// Normalized base URL without a trailing slash (for example `https://host/v1`).
	pub BaseURL: String,

	/// Model identifier sent in the request body and shown in the model
	/// picker.
	pub Model: String,

	/// Optional bearer credential; never serialized, logged or echoed back.
	pub APIKey: Option<String>,

	/// Model family shown to the workbench model picker.
	pub Family: String,

	/// Model version string shown to the workbench model picker.
	pub Version: String,

	/// Maximum number of input tokens the model accepts.
	pub MaxInputTokens: u32,

	/// Maximum number of output tokens the model produces.
	pub MaxOutputTokens: u32,
}

impl ModelEndpoint {
	/// Normalizes and validates the endpoint values; refuses an empty or
	/// non-HTTP(S) base URL, an empty model identifier, an empty API key and a
	/// zero token bound.
	pub fn Resolve(
		BaseURL: &str,

		Model: &str,

		APIKey: Option<&str>,

		Family: Option<&str>,

		Version: Option<&str>,

		MaxInputTokens: u32,

		MaxOutputTokens: u32,
	) -> Result<ModelEndpoint, String> {
		let BaseURL = BaseURL.trim().trim_end_matches('/').to_string();

		if BaseURL.is_empty() {
			return Err(String::from("model endpoint base URL is empty"));
		}

		if !(BaseURL.starts_with("http://") || BaseURL.starts_with("https://"))
		{
			return Err(format!(
				"model endpoint base URL '{BaseURL}' is not http(s)"
			));
		}

		let Model = Model.trim().to_string();

		if Model.is_empty() {
			return Err(String::from(
				"model endpoint model identifier is empty",
			));
		}

		if MaxInputTokens == 0 || MaxOutputTokens == 0 {
			return Err(String::from(
				"model endpoint token bounds must be positive",
			));
		}

		let APIKey = match APIKey.map(str::trim) {
			Some(Key) if Key.is_empty() => {
				return Err(String::from("model endpoint API key is empty"));
			},

			Some(Key) => Some(Key.to_string()),

			None => None,
		};

		let Family = Family
			.map(str::trim)
			.filter(|Each| !Each.is_empty())
			.unwrap_or(DefaultFamily)
			.to_string();

		let Version = Version
			.map(str::trim)
			.filter(|Each| !Each.is_empty())
			.unwrap_or(DefaultVersion)
			.to_string();

		Ok(Self {
			BaseURL,
			Model,
			APIKey,
			Family,
			Version,
			MaxInputTokens,
			MaxOutputTokens,
		})
	}

	/// The OpenAI-compatible chat-completions URL for this endpoint.
	pub fn CompletionsURL(&self) -> String {
		format!("{}/chat/completions", self.BaseURL)
	}

	/// The typed stock `LanguageModelChatCapabilities` row for this endpoint:
	/// text-only one-shot completion, so no image input and no tool calling.
	pub fn Capabilities(&self) -> Value {
		json!({
			"imageInput": false,
			"toolCalling": false,
		})
	}

	/// The model picker row the provider's
	/// `provideLanguageModelChatInformation` callback returns.
	pub fn Information(&self) -> Value {
		json!({
			"capabilities": self.Capabilities(),
			"family": self.Family,
			"id": self.Model,
			"maxInputTokens": self.MaxInputTokens,
			"maxOutputTokens": self.MaxOutputTokens,
			"name": self.Model,
			"tooltip": format!("{}", self.BaseURL),
			"version": self.Version,
		})
	}
}

use serde_json::{Value, json};
