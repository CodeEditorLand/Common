//! # Template: Common's local lexeme
//!
//! ## Contract
//!
//! - `Meta_Option(Value, Key)` and `Meta_Text(Value, Key)`: extract an optional
//!   parsed value or a cloned string from a string-keyed metadata map.
//! - `Require_Argument(Value, Name, Reason)`: returns the value or
//!   `Error::Common::Enum::InvalidArgument` naming the argument and reason.
//! - Refuses a shape whose fold fails at the shape's name span (mechanism:
//!   `L!` expansion); `C!` has only these three arms.
//!
//! ## Limits
//!
//! - Covers only `HashMap<String, String>` metadata and the `InvalidArgument`
//!   refusal; the shared `Factory::T!` lexicon owns the `serde_json::Value`
//!   extraction shapes.
//!
//! Because: `Transport::Request` reads `timeout_ms` and `priority` from
//! metadata, and `IPC::Proxy` refuses a call without a `Method` string; both
//! shapes are declared once here instead of repeating the parse-or-refuse rule
//! at each call site.

use Lexeme::L;

L! {
	local C

	shape Meta_Option(Value, Key) = quote {
		(#Value).get(#Key).and_then(|Each| Each.parse().ok())
	};

	shape Meta_Text(Value, Key) = quote {
		(#Value).get(#Key).cloned()
	};

	shape Require_Argument(Value, Name, Reason) = quote {
		(#Value).ok_or_else(|| crate::Error::Common::Enum::InvalidArgument {
			ArgumentName:(#Name).to_string(),
			Reason:(#Reason).to_string(),
		})
	};
}
