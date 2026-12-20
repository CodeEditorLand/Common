//! # Utility: serde helpers for DTO fields
//!
//! ## Contract
//!
//! - `URLSerializationHelper::serialize(URLInstance, SerializerInstance) ->
//!   Result<S::Ok, S::Error>`: writes the URL's string form through
//!   `Serializer::serialize_str`.
//! - `URLSerializationHelper::deserialize(DeserializerInstance) -> Result<Url,
//!   D::Error>`: reads a string and parses it as a `url::Url`.
//! - Refuses a value that is not a string or not a parsable URL (mechanism:
//!   `String::deserialize` and `Url::parse(...).map_err(...)`).
//!
//! ## Limits
//!
//! - Does not validate a URL beyond `url::Url::parse`.
//! - Does not choose whether a field is optional: the caller's DTO decides
//!   that.

/// Serializes and deserializes `url::Url` as a string, for DTO fields that
/// carry a URL.
pub mod URLSerializationHelper {
	use serde::{self, Deserialize, Deserializer, Serializer};

	use url::Url;

	/// Serializes a URL as its string form.
	pub fn serialize<S>(
		URLInstance:&Url,

		SerializerInstance:S,
	) -> Result<S::Ok, S::Error>
	where
		S: Serializer, {
		SerializerInstance.serialize_str(URLInstance.as_str())
	}

	/// Deserializes a URL from a string.
	///
	/// # Errors
	///
	/// Returns `D::Error` when the value is not a string or the string is not a
	/// parsable URL.
	pub fn deserialize<'de, D>(
		DeserializerInstance:D,
	) -> Result<Url, D::Error>
	where
		D: Deserializer<'de>, {
		let StringValue = String::deserialize(DeserializerInstance)?;

		Url::parse(&StringValue).map_err(serde::de::Error::custom)
	}
}
