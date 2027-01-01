//! # Chat::ModelEndpoint::Response: the parsed chat-completions response
//!
//! ## Contract
//!
//! - `ModelEndpointResponse`: `Content`, optional `FinishReason` and the
//!   optional token `Usage` (`PromptTokens`, `CompletionTokens`,
//!   `TotalTokens`).
//! - `Parse(&Value) -> Result<ModelEndpointResponse, String>`: refuses an
//!   OpenAI error body (`error` object), a body with no `choices` array or an
//!   empty choice list, and a first choice whose `message.content` is neither a
//!   string nor absent; a missing or null content is the empty text (a
//!   tool-call-only or empty reply).
//! - `JSON(&self) -> Value`: the wire JSON answer `{ content, finishReason,
//!   usage }` the provider maps back to `LanguageModelResponsePart` text parts.
//!
//! ## Limits
//!
//! - Reads only the first choice: no multi-choice, streaming delta or tool-call
//!   parsing.
//! - Does not estimate tokens when the endpoint omits `usage`.

/// One parsed chat-completions response.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct ModelEndpointResponse {
	/// The assistant text content of the first choice.
	pub Content: String,

	/// The endpoint's finish reason, when it reported one.
	pub FinishReason: Option<String>,

	/// The prompt (input) token count, when the endpoint reported usage.
	pub PromptTokens: Option<u64>,

	/// The completion (output) token count, when the endpoint reported usage.
	pub CompletionTokens: Option<u64>,

	/// The total token count, when the endpoint reported usage.
	pub TotalTokens: Option<u64>,
}

impl ModelEndpointResponse {
	/// Parses one OpenAI-compatible chat-completions response body.
	pub fn Parse(Body: &Value) -> Result<ModelEndpointResponse, String> {
		if let Some(Error) = Body.get("error") {
			let Message = Error
				.get("message")
				.and_then(|Each| Each.as_str())
				.unwrap_or("the model endpoint returned an error");

			return Err(format!("model endpoint error: {Message}"));
		}

		let Choices =
			Body.get("choices").and_then(|Each| Each.as_array()).ok_or_else(
				|| String::from("model endpoint response has no choices array"),
			)?;

		let Some(First) = Choices.first() else {
			return Err(String::from("model endpoint response has no choices"));
		};

		let Content =
			match First.get("message").and_then(|Each| Each.get("content")) {
				None | Some(Value::Null) => String::new(),

				Some(Value::String(Text)) => Text.clone(),

				Some(_) => {
					return Err(String::from(
						"model endpoint response message content is not text",
					));
				},
			};

		let FinishReason = First
			.get("finish_reason")
			.and_then(|Each| Each.as_str())
			.map(str::to_string);

		let Usage = Body.get("usage");

		let PromptTokens = Usage
			.and_then(|Each| Each.get("prompt_tokens"))
			.and_then(Value::as_u64);

		let CompletionTokens = Usage
			.and_then(|Each| Each.get("completion_tokens"))
			.and_then(Value::as_u64);

		let TotalTokens = Usage
			.and_then(|Each| Each.get("total_tokens"))
			.and_then(Value::as_u64);

		Ok(Self {
			Content,
			FinishReason,
			PromptTokens,
			CompletionTokens,
			TotalTokens,
		})
	}

	/// The wire JSON answer: `{ content, finishReason, usage }`.
	pub fn JSON(&self) -> Value {
		let mut Out = json!({
			"content": self.Content,
			"finishReason": self.FinishReason,
		});

		let mut Usage = serde_json::Map::new();

		if let Some(PromptTokens) = self.PromptTokens {
			Usage.insert(String::from("promptTokens"), json!(PromptTokens));
		}

		if let Some(CompletionTokens) = self.CompletionTokens {
			Usage.insert(
				String::from("completionTokens"),
				json!(CompletionTokens),
			);
		}

		if let Some(TotalTokens) = self.TotalTokens {
			Usage.insert(String::from("totalTokens"), json!(TotalTokens));
		}

		if !Usage.is_empty() {
			Out["usage"] = Value::Object(Usage);
		}

		Out
	}
}

use serde_json::{Value, json};
