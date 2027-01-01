//! # Chat::ModelEndpoint::Request: one OpenAI-compatible chat-completions request body
//!
//! ## Contract
//!
//! - `ModelEndpointRequest`: `Model`, `Messages` and optional `MaxTokens`.
//! - `Parse(&Value) -> Result<ModelEndpointRequest, String>`: reads the
//!   `languageModelEndpoint:complete` wire payload `{ model, messages: [{ role,
//!   content }], maxTokens? }`; refuses a missing or empty model, an empty
//!   message list and a non-positive `maxTokens`.
//! - `Body(&self) -> Value`: builds the OpenAI-compatible chat-completions body
//!   `{ model, messages }`; `max_tokens` appears only when the request sets
//!   `MaxTokens`.
//!
//! ## Limits
//!
//! - One-shot non-streaming body: no `stream`, `tools`, `temperature` or `stop`
//!   fields.
//! - Does not apply the endpoint token bound: the stock workbench provider
//!   trims the conversation; the endpoint's own limit is the model's.

/// One chat-completions request.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModelEndpointRequest {
	/// The model identifier the endpoint serves.
	pub Model: String,

	/// The chat messages, in upstream order.
	pub Messages: Vec<ModelEndpointMessage>,

	/// Optional output-token cap for this request.
	pub MaxTokens: Option<u32>,
}

impl ModelEndpointRequest {
	/// Parses one request from the `languageModelEndpoint:complete` wire
	/// payload.
	pub fn Parse(Payload: &Value) -> Result<ModelEndpointRequest, String> {
		let Model = Payload
			.get("model")
			.and_then(|Each| Each.as_str())
			.map(str::trim)
			.filter(|Each| !Each.is_empty())
			.ok_or_else(|| String::from("model endpoint request has no model"))?
			.to_string();

		let Messages = Payload
			.get("messages")
			.and_then(|Each| Each.as_array())
			.ok_or_else(|| {
				String::from("model endpoint request has no messages array")
			})?;

		let mut Parsed = Vec::with_capacity(Messages.len());

		for Each in Messages {
			Parsed.push(ModelEndpointMessage::Parse(Each)?);
		}

		if Parsed.is_empty() {
			return Err(String::from("model endpoint request has no messages"));
		}

		let MaxTokens = match Payload.get("maxTokens") {
			Some(Value::Null) | None => None,

			Some(Value::Number(Number)) => {
				match Number.as_u64() {
					Some(Parsed)
						if Parsed > 0 && Parsed <= u64::from(u32::MAX) =>
					{
						Some(Parsed as u32)
					},

					_ => {
						return Err(String::from(
							"model endpoint request maxTokens must be a positive integer",
						));
					},
				}
			},

			Some(_) => {
				return Err(String::from(
					"model endpoint request maxTokens must be a positive integer",
				));
			},
		};

		Ok(Self { Model, Messages: Parsed, MaxTokens })
	}

	/// The OpenAI-compatible chat-completions JSON body.
	pub fn Body(&self) -> Value {
		let Messages: Vec<Value> =
			self.Messages.iter().map(|Each| Each.JSON()).collect();

		let mut Body = json!({
			"messages": Messages,
			"model": self.Model,
		});

		if let Some(MaxTokens) = self.MaxTokens {
			Body["max_tokens"] = json!(MaxTokens);
		}

		Body
	}
}

use serde_json::{Value, json};

use super::Message::ModelEndpointMessage;
