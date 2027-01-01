//! # Chat::ModelEndpoint::Message: one chat-completion message and its role
//!
//! ## Contract
//!
//! - `ModelEndpointRole`: closed role set `System | User | Assistant | Tool`;
//!   `As_Str` returns the OpenAI role word and `Parse` accepts the role word
//!   trimmed and case-folded, refusing an unknown role.
//! - `ModelEndpointMessage`: `Role` and `Content`; `JSON` builds the
//!   OpenAI-compatible `{ role, content }` message object and `Parse` reads
//!   one back, refusing a missing role, an unknown role or a non-string
//!   content.
//!
//! ## Limits
//!
//! - Text content only: no tool calls, image parts or reasoning fields.
//! - Does not validate the content's token budget: the endpoint token bound is
//!   the provider's responsibility.

/// One chat-completion role.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ModelEndpointRole {

	System,

	User,

	Assistant,

	Tool,
}

impl ModelEndpointRole {

	/// The OpenAI-compatible role word.
	pub const fn As_Str(self) -> &'static str {
		match self {
			Self::System => "system",

			Self::User => "user",

			Self::Assistant => "assistant",

			Self::Tool => "tool",
		}
	}

	/// Parses a role word; refuses an unknown role.
	pub fn Parse(Text:&str) -> Result<Self, String> {
		match Text.trim().to_ascii_lowercase().as_str() {
			"system" => Ok(Self::System),

			"user" => Ok(Self::User),

			"assistant" => Ok(Self::Assistant),

			"tool" => Ok(Self::Tool),

			Other => Err(format!("unknown chat role '{Other}'")),
		}
	}
}

/// One chat-completion message.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModelEndpointMessage {

	/// The message role.
	pub Role:ModelEndpointRole,

	/// The message text.
	pub Content:String,
}

impl ModelEndpointMessage {

	/// The OpenAI-compatible `{ role, content }` message object.
	pub fn JSON(&self) -> Value {
		json!({
			"content": self.Content,
			"role": self.Role.As_Str(),
		})
	}

	/// Parses one `{ role, content }` chat message; refuses a missing role, an
	/// unknown role or a non-string content.
	pub fn Parse(Input:&Value) -> Result<ModelEndpointMessage, String> {
		let Role = Input
			.get("role")
			.and_then(|Each| Each.as_str())
			.ok_or_else(|| String::from("chat message has no role"))?;

		let Content = Input
			.get("content")
			.and_then(|Each| Each.as_str())
			.ok_or_else(|| String::from("chat message has no text content"))?;

		Ok(Self {
			Role: ModelEndpointRole::Parse(Role)?,

			Content: Content.to_string(),
		})
	}
}

use serde_json::{Value, json};
